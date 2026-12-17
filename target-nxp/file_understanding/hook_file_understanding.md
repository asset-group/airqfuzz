# Understanding the Current KW41Z Hook and Common Bridge

Last reviewed: 2026-09-15

## 1. Current validated target

The active KW41Z BLE target uses:

- Firmware hook: `target-nxp/hook.rs`
- Active Rune bridge: `emulator/src/hooks/custom/common_unix.rs`
- BLE central/state machine: `scripts/ble_stack_update.py`
- Hardware-visible KW41Z state: `peripherals/src/kw41z.rs`
- Radio-deadline integration: `emulator/src/lib.rs`
- Canonical input: `target-nxp/good_input/input-217.bin`

The current replay reaches:

`ADV_IND -> SCAN_REQ -> ADV_IND -> CONNECT_REQ -> EMPTY_PDU ->`
`LL_VERSION_IND -> LL_FEATURE_REQ/RSP -> LL_LENGTH_REQ/RSP ->`
`ATT_EXCHANGE_MTU_REQ/RSP -> SM_PAIRING_REQ ->`
`SM_PAIRING_FAILED_0x05`

The validated execution is 6,075,091 basic blocks, 8 causal `Radio_0`
interrupts, and 211 consumed MMIO input values. Validation log after the latest
safe cleanup: `/tmp/kw41z-minimum-safe-cleanup.log`.

## 2. Responsibility boundaries

| File | Current responsibility |
|---|---|
| `target-nxp/hook.rs` | Target-specific patches, symbol interception, event orchestration, packet logging |
| `common_unix.rs` | Rune API, Python calls, hex conversion, KW41Z-to-peripheral adapters |
| `ble_stack_update.py` | BLE central protocol phase, packet construction, response matching |
| `peripherals/src/kw41z.rs` | BTLE registers, W1C, RX FIFO, CONNECT_REQ loading, UID, radio deadlines |
| `emulator/src/lib.rs` | Advance deadlines during execution/WFI and request the shared `Radio_0` IRQ |

Making `hook.rs` shorter is useful only when logic moves to the correct owner.
Deleting hardware state and replacing it with branch patches would reduce lines
while weakening the meaning of fuzzing results.

## 3. Hook state

`State` contains orchestration state that is not directly visible as a KW41Z
register or FIFO.

| Field | Purpose | Verdict |
|---|---|---|
| `data_connection` | Distinguishes advertising FIFO writes from connection TX and identifies the first anchor | Keep for now |
| `advertising_data_hex` | Firmware-loaded AD structure captured at the LL FIFO boundary | Keep |
| `scan_response_data_hex` | Firmware-loaded scan-response data | Keep, although empty in this image |
| `advertising_radio_active` | Tracks LL command `0x40`/`0x41` for scheduling | Keep unless command state moves into the peripheral |
| `advertising_exchange_phase` | Selects first SCAN_REQ event, then CONNECT_REQ event | Candidate to move into Python |
| `central_connect_req_hex` | Holds Scapy CONNECT_REQ until the next advertising event | Keep until advertising peer state moves |
| `advertising_event_armed` | Prevents duplicate advertising deadlines | Keep unless the clock exposes `is_armed()` |
| `connection_event_armed` | Prevents duplicate connection deadlines | Keep unless the clock exposes `is_armed()` |
| `pending_connection_rx_pdu_hex` | Central PDU waiting for the next anchor | Keep |
| `pending_connection_rx_type` | Logging/type metadata for the pending PDU | Can later be returned with the PDU |
| `pending_connection_rx_ack` | Whether central RX acknowledges prior peripheral TX | Can later be returned with the PDU |
| `pending_connection_tx_payload_hex` | Firmware TX bytes retained until descriptor supplies LLID/length | Keep |

All state resets before every input. Cross-input BLE state would make corpus
results nondeterministic.

## 4. Firmware patches

### 4.1 Clock and oscillator

- `CLOCK_InitOsc0 -> bx lr`
- NOP wait branches at `0x00022c5a` and `0x00022c6a`

The remaining patches replace oscillator ready behavior that QEMU does not
provide. The finite 30,000-iteration `CLOCK_CONFIG_FllStableDelay` now executes
normally; removing its performance-only bypass adds 30,002 basic blocks without
changing the MTU path.

**Verdict:** keep until an MCG/OSC model supplies the real transitions.

### 4.2 XCVR substitutions

- `0x0001d488`: provide radio version `0x03`.
- `0x0001e022`: remove absent XCVR TSM warm-up wait.
- `0x0001e3c4`: remove the same wait in `rx_dc_est_average`.
- `0x0001e3d2`: provide a neutral DCOC sample.

The surrounding XCVR configuration remains firmware-owned.

**Verdict:** keep. A full analog XCVR model is larger and adds little value for
the current digital radio/LL target.

### 4.3 Production flash

- `NV_ReadHWParameters` fills the packed 0x4a-byte structure with `0xff` and
  returns invalid-production-data status `1`.
- `NV_WriteHWParameters` is patched directly with `movs r0,#0; bx lr`, reporting
  successful persistence to absent flash without a runtime hook.

This preserves the firmware UID/SHA/address derivation path.

**Verdict:** keep the read semantics. The write-side runtime hook has been
removed; the direct ABI-safe return patch was replay-validated.

### 4.4 AES/LTC bypass

`AES_128_Encrypt` returns immediately because LTC is absent and the current
image has pairing/bonding disabled. The unencrypted MTU path does not consume a
valid AES output.

**Verdict:** keep the firmware bypass for this scope. The unused software AES
Rune export, implementation, S-box, and unit test were removed from
`common_unix.rs` after replay validation. A correct AES implementation is
required again before crypto-related fuzzing.

### 4.5 BTLE read leaves

- `pfd_read_llh_register -> bx lr`; the entry hook supplies stored state.
- `pfd_read_llh_fifo -> bx lr`; the entry hook copies modeled FIFO bytes.
- `0x00002bfc` supplies reset-state `BLE_ARB_CTRL=0` for absent XCVR MMIO.

**Verdict:** keep. Removing these destroys coherent read-after-write and FIFO
behavior.

### 4.6 Application TPM scope bypass

- `StackTimer_GetCounterValue` returns zero.
- TPM start, stop, compare, and clear leaves return immediately.

No TPM IRQ is injected. Heart-rate, battery, PB1 debounce, and application
advertising timeout are outside scope. Radio clocks schedule BLE events.

**Verdict:** keep the narrow leaves while TPM is absent. Do not restore a TPM
model unless timer-driven application behavior becomes fuzzing scope.

### 4.7 Battery reading

`BOARD_GetBatteryLevel` returns 92%, matching the earlier nominal 3.00 V model.

**Verdict:** keep. It is simpler than ADC/bandgap/DCDC models and does not alter
radio, LL, or ATT behavior.

### 4.8 Application auto-start

At `0x0001d030`, the third final `TMR_AllocateTimer` call in `BleApp_Config` is
replaced with `bl BleApp_Start` after GAP/GATT/service/data configuration.

The real GAP, HCI, controller, LL, and radio paths execute afterward.

**Verdict:** keep for this radio-focused image. Restore PB1/TPM only if button or
debounce behavior becomes part of the target.

### 4.9 `TMR_Task` scheduler patch

The NOP at `0x000200da` prevents a compiled RTOS `while (1)` task from starving
other tasks after the cooperative emulation `OSA_EventWait` marks it blocked but
returns.

**Verdict:** keep until task suspension/context switching is modeled. This is
the most software-sensitive remaining patch and requires an A/B replay if changed.

## 5. Active runtime hooks

### 5.1 Version-handler completion

The `ll_handle_version_indication_pdu` hook is functional, not diagnostic. The
Python peer sends `LL_FEATURE_REQ` only after the real firmware version handler
executes.

**Verdict:** keep unless an equivalent completion signal is obtained at a lower
hardware boundary.

### 5.2 Link-layer TX/RX

`hook_link_layer` observes:

- `pfd_write_llh_fifo`: advertising and scan-response payload loads.
- `pfd_write_llh_memory`: connection TX payload bytes.
- `llh_update_data_descriptor`: LLID/length for captured TX bytes.
- `pfd_read_llh_fifo`: descriptor/payload/trailer reads.

Payload and descriptor are captured separately because the real controller
writes them separately.

**Verdict:** keep. A future MMIO/DMA BTLE model may replace these hooks only if
it preserves the same data and timing.

### 5.3 BTLE registers and connection events

`hook_ll_registers` preserves firmware writes, supplies reads, observes LL
advertising commands, rearms advertising through real result acknowledgement at
`0x10`, and materializes central packets only at connection deadlines.

**Verdict:** keep. This is the minimum coherent controller boundary.

### 5.4 Production-data read and board UID bypass

The remaining runtime hook fills the absent production-data structure with
`0xff`, causing the real controller setup to derive a fallback address. There is
no longer an `NV_WriteHWParameters` runtime hook or synthetic board UID hook.

`BOARD_GetMCUUid` is a documented no-op patch. Its callers initialize UID bytes
and length to zero, so controller setup deterministically hashes an empty input
while pairing-key setup remains inactive. This is sufficient only for the
current pairing-disabled radio/LL/ATT target.

**Verdict:** keep the production-data read hook and UID no-op patch. Restore UID
semantics if pairing, privacy, bonding, signing, or identity becomes in scope.

### 5.5 Advertising radio

The advertising interrupt hook reconstructs `ADV_IND` from firmware-loaded data,
firmware-programmed address registers, and address type. Python supplies only
the external SCAN_REQ/CONNECT_REQ.

**Verdict:** keep result materialization and timing. Advertising peer phase can
later move to Python.

## 6. Packet ownership

### Advertising TX

Firmware supplies the AD data. The hook/common bridge adds the hardware PDU
header and advertiser address only at a scheduled radio event.

### Advertising RX

Python/Scapy creates SCAN_REQ and CONNECT_REQ. These are external packets, not
firmware output.

### Connection RX

Python selects the next central PDU. `common_unix.rs` converts it to KW41Z FIFO
form. The peripheral atomically exposes FIFO, occupancy, result, interrupt, RX
count, and ACK state.

### Connection TX

Firmware writes payload and descriptor. The hook reconstructs/classifies the
PDU and gives it to Python. Python advances only after an expected response.

### Optional U-Fuzz mutation boundary

U-Fuzz support is implemented only through the active Unix hook module:

- `emulator/src/hooks/custom/ufuzz.rs` owns the ZMQ request envelope and
  synchronous REQ/REP exchange.
- `emulator/src/hooks/custom/common_unix.rs` exports the narrow Rune functions
  used by `target-nxp/hook.rs`.
- Inactive `emulator/src/hooks/custom/common.rs` is intentionally unchanged.

`target-nxp/hook.rs` is the fuzzing hook and always uses the bridge. Start the
Docker-side REP server before running it. For standalone emulation, manually
select `target-nxp/hook_without_fuzzer.rs` in the launcher instead:

```bash
export HOOK_FILE=$TARGET/hook_without_fuzzer.rs
```

The reference transport and packet configuration are preserved exactly:
`tcp://127.0.0.1:5555`, event `00` for peripheral TX, event `01` for central RX,
packet type `0` for advertising, and packet type `1` for the data channel.
The fuzzing hook blocks waiting for the matching REP reply exactly like the
reference implementation. The standalone hook contains no U-Fuzz callsites and
therefore does not require the Docker server.

Peripheral TX packets are sent to U-Fuzz for observation, but their returned
value is not written back into firmware because transmission has already been
produced by the real firmware descriptor/payload path. Central RX packets are
sent immediately before hardware loading or radio-event queuing, and the
returned PDU is the packet exposed to firmware. This keeps
`scripts/ble_stack_update.py` responsible for protocol sequencing while U-Fuzz
is responsible only for mutation.

The copied main-branch client in `scripts/zmq_socket/src/main.rs` was compared
byte-for-byte with this implementation. Both construct:

`event byte + 17-byte WDissector header + 4-byte access address + BLE PDU + 3-byte CRC placeholder`

The adapter has exact-frame regression tests for the advertising sample used by
that client and for the data-channel sample retained in the main-branch bridge.
The Rust adapter uses byte-level field updates rather than string slicing, but
the resulting wire bytes are identical.

KW41Z bridge data PDUs contain one framework metadata byte at index two. The
U-Fuzz adapter removes it before constructing the on-air envelope and restores
a zero metadata byte after receiving a mutated data PDU. Advertising packets do
not use this conversion.

Current limitation: the Python-selected pending packet type and peer-ACK flag
are captured before mutation. A mutation of SN/NESN bits therefore changes the
firmware-visible PDU header but does not yet recompute the separate modeled ACK
status. Preserve this behavior until the real Docker strategy is tested, then
derive ACK metadata from the returned header if U-Fuzz strategies mutate those
bits in practice.

The first live Docker replay confirmed that this is an actual mutation boundary,
not only a framing shim. U-Fuzz changed a queued ATT request header from `02` to
`4f`; firmware consequently interpreted the packet as link-layer control and
transmitted `LL_UNKNOWN_RSP`. Therefore a fuzzing replay is not required to
reach the normal MTU milestone. The correct success criterion is that returned
bytes are exposed through the causal radio/FIFO path and firmware behavior
changes accordingly.

The packet-type banner records the packet chosen by `ble_stack_update.py` before
mutation. The following `U-Fuzz RX mutation` record contains the authoritative
firmware-visible bytes. Keep those concepts separate: U-Fuzz may intentionally
make the returned packet undecodable as the originally selected type.

## 7. `common_unix.rs` versus `common.rs`

`emulator/src/hooks/custom.rs` installs `common_unix::module(...)`; therefore
`common_unix.rs` is active for this repository configuration.

`common.rs` is compiled but not installed into Rune. It contains an older,
incomplete duplicate of socket/BLE helpers and only a subset of KW41Z APIs.
Updating both files in lockstep does not improve current execution and risks
maintaining two divergent implementations.

### Active `common_unix.rs` categories

1. Generic patch and hex helpers.
2. Legacy Unix-socket bridge used by older/nRF52 hooks.
3. Legacy BLE reply helpers used by older/nRF52 hook variants.
4. Embedded Python loading of `ble_stack_update.py`.
5. KW41Z packet/state-machine wrappers.
6. Narrow exports into `peripherals::kw41z`.

### Latest safe cleanup

The following zero-caller code was removed and replay-validated:

- Rune export of `build_kw41z_conn_rx_fifo`; it remains an internal adapter.
- Unused Rust wrapper/export for `build_kw41z_central_request`; Python calls its
  own helper internally.
- Inactive SVD-backed generic `KW41Z` platform struct and commented selection.
- Unused software AES Rune API and implementation. `common.rs` contained no AES
  implementation; the removed code existed only in active `common_unix.rs`.

### Common bridge candidates

| Candidate | Safety assessment |
|---|---|
| Remove old socket globals/functions | Not safe repo-wide until `target-zephyr/hook_unix.rs` and old workflows are retired |
| Remove legacy empty/data reply globals | Not safe repo-wide without auditing retained nRF52 variants |
| Return PDU, type, and ACK as one Python result | Good simplification; bridge/hook refactor plus replay required |
| Move device-address conversion into peripheral | Small ownership cleanup, little line-count benefit |
| Remove or rename inactive `common.rs` | Only after deciding whether non-Unix support is required |

## 8. Simplification plan

### Tier 1: proven safe and completed

- Removed inactive generic `KW41Z` platform stub.
- Removed two unused KW41Z Rune exports/wrappers.
- Replaced the `NV_WriteHWParameters` runtime hook with a direct status return.
- Removed the zero-caller software AES bridge while retaining the explicit
  firmware LTC bypass.
- Removed the synthetic board UID hook/model after the no-UID replay preserved
  the full milestone and exact counts.
- Shared one private `RadioEventClock` implementation between the independent
  advertising and connection clock instances.
- Removed the performance-only `CLOCK_CONFIG_FllStableDelay` bypass; the real
  finite delay now executes.
- Removed the unused `StackTimer_ClearIntFlag` bypass after a no-effect A/B.
- Removed the always-true `log_details` state field and redundant standalone
  `pfd_read_llh_fifo` marker while retaining canonical FIFO byte logs.
- Preserved the full MTU/SMP milestone; the documented basic-block baseline is
  now 6,075,091 because the real finite FLL settling delay executes.

### Tier 2: behavior-neutral cleanup

- Delete the commented milestone-hook catalogue from `hook.rs`; keep temporary
  tracing in separate investigation hooks.
- Add named constants for caller addresses and BTLE offsets.

These still deserve one replay because Rune is parsed dynamically.

### Tier 3: structural refactors requiring A/B validation

- Return pending central PDU/type/ACK as one bridge result.
- Move advertising exchange phase and pending CONNECT_REQ into Python.
- Move advertising command/armed state into a focused BTLE radio state.

### Do not remove for line-count reasons

- BTLE read-after-write and W1C semantics.
- RX FIFO cursor/occupancy behavior.
- CONNECT_REQ loading.
- Advertising/connection deadlines and WFI handling.
- Interrupt-enable checks and acknowledgement-gated rearming.
- Separate TX payload/descriptor interception.
- Functional version-handler completion hook.
- Per-input reset of Python, hook, FIFO, and deadlines.

The 2026-09-17 removal experiments reinforce the first two radio items:

- Omitting CONNECT_REQ hardware loading made the `input-217` fuzz prefix hit
  500,000,000 basic blocks and 238,310 IRQs before mutation could start.
- Replacing both deadlines with generic periodic Radio_0 injection delivered
  1,200 IRQs but did not reach an on-air ADV_IND or any connection milestone.
- The available TIMER/RTC peripheral code is nRF52-specific; target-nxp has no
  already-active normal hardware timer capable of scheduling KW41Z BTLE events.

## 9. Review rule

A simplification is acceptable only when:

1. Advertising data still originates from firmware.
2. External packets remain standards-valid Python/Scapy packets.
3. Register/FIFO/result/ACK state changes atomically at a causal radio event.
4. `Radio_0` comes from an armed deadline, not proximity to a desired function.
5. Firmware still executes real connection, LL, L2CAP, ATT, and SMP handlers.
6. `input-217.bin` still reaches real `ATT_EXCHANGE_MTU_RSP` without a new
   software branch patch.
