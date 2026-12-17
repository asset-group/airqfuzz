# Understanding `peripherals/src/kw41z.rs`

Last reviewed: 2026-09-17

## 1. Purpose and scope

This file is not a complete KW41Z SoC model. It implements the small
hardware-visible state needed by the current BLE radio/LL/ATT target:

1. A partial 16-bit BTLE register bank.
2. One active connection RX FIFO and cursor.
3. Atomic connection result, occupancy, RX count, and ACK effects.
4. Partial hardware loading of an accepted CONNECT_REQ.
5. One advertising-radio deadline.
6. One connection-radio deadline.

Application TPM, PB1, PORTB, GPIO, battery ADC, full XCVR analog behavior, and a
generic KW41Z MMIO platform are intentionally not modeled.

## 2. Active components

| Component | Needed for MTU path? | Completeness | Verdict |
|---|---:|---|---|
| BTLE register bank | Yes | Partial | Keep |
| W1C/result relationships | Yes | Observed registers only | Keep |
| Connection RX FIFO | Yes | One event, connection zero | Keep |
| CONNECT_REQ loader | Yes | Selected consumed fields | Keep |
| Advertising deadline | Yes | One pending event | Keep |
| Connection deadline | Yes | One pending event | Keep |
| Legacy generic `KW41Z` struct | No | Removed on 2026-09-15 | Do not restore without platform integration |

## 3. Shared state and reset

The active process-global states are:

- `BTLE_STATE`
- `ADVERTISING_EVENT_CLOCK`
- `CONNECTION_EVENT_CLOCK`

Each is protected by a Rust `Mutex`. The mutex does not represent a hardware
lock; it prevents the emulator, Rune bridge, and deadline scheduler from seeing
partially updated host-side state.

All three are reset before every input. This prevents corpus inputs from
inheriting registers, an unread FIFO, or a pending radio event.

## 4. Partial BTLE register bank

### Representation

`BtleState.registers` contains `0x400` halfwords, covering aligned byte offsets
`0x000` through `0x7fe`.

The fixed array costs 2048 bytes. It is simpler than a match/map for every
firmware-written offset while preserving unknown but valid writes for later
reads.

### Access functions

- `reset_btle_state()`
- `read_btle_register(offset)`
- `write_btle_register(offset, value)`
- `set_btle_register_bits(offset, bits)`
- `clear_btle_register_bits(offset, bits)`

Normal firmware writes are retained. Hardware-event code uses set/clear helpers
so it does not accidentally apply firmware W1C semantics to hardware assertions.

### W1C behavior

Observed W1C semantics are implemented for:

- `0x04`: global LL interrupt status.
- `0x10`: advertising result/status.
- `0x54`: connection-zero result/status.
- `0x96`: connection acknowledgment status.

When the last advertising result bit at `0x10` clears, global interrupt type 1
at `0x04` deasserts. When the last connection-zero result bit at `0x54` clears,
global connection interrupt type 8 deasserts.

Binary Ninja confirmed:

`llh_isr_handler -> ll_clear_interrupt(1, result) ->`
`pfd_write_llh_register(0x10, result)`

The next advertising interval is rearmed only after firmware acknowledges
completion bit `0x0002` at `0x10`.

### Why it is necessary

Without storage, each absent BTLE read can consume an independent fuzz value.
Firmware could observe impossible combinations such as:

- RX-ready with no FIFO data.
- ACK for a descriptor that was never transmitted.
- Advertising disabled while completion is pending.
- Connection result with unrelated connection parameters.

Directed weights cannot repair these inconsistent hardware observations.

### Intentional omissions

- Full reset values for every BTLE register.
- Access-size/alignment faults.
- Reserved-bit masks.
- Multiple connection windows.
- Hardware validation for every command.
- RF channel, CRC, whitening, RSSI, and analog timing.

Add behavior only when source/disassembly proves firmware observes it and a
validated path needs it.

## 5. Connection RX FIFO and atomic event

### State

- `rx_fifo: Vec<u8>`
- `rx_offset: usize`

### Materialization

`materialize_connection_rx()` installs one event while holding the BTLE lock:

- FIFO bytes and cursor reset.
- Global connection interrupt type 8 at `0x04`.
- RX count at `0x58`.
- RX FIFO occupancy at `0x56`.
- RX-ready and optional first-anchor bits at `0x54`.
- Optional peer ACK state at `0x96`/`0x94`.

FIFO bytes are constructed through `common_unix.rs` and
`ble_stack_update.py`; the peripheral owns the hardware-visible transaction.

### Reads

`read_connection_rx_fifo(0x400, length)` returns the next chunk. The real
controller reads descriptor, payload, and trailer in several calls.

Occupancy clears only after all bytes are consumed. Reads from another offset or
with no active event return zero-filled hardware-idle bytes.

### Why it is necessary

Writing a complete PDU directly into firmware memory would skip the real FIFO
reader, descriptor parser, LL handlers, ACL delivery, and status clear path.

### Intentional omissions

- Multiple queued packets or connections.
- FIFO overflow/underflow flags.
- CRC/RSSI/timestamp metadata.
- Packet corruption/reception errors.
- Concurrent RX while the prior event is being drained.

The hook must not overwrite the active FIFO before it is consumed.

## 6. CONNECT_REQ hardware loading

`load_connect_request()` checks the basic advertising PDU type/length and copies
fields that firmware later reads from BTLE registers.

| CONNECT_REQ field | Packet bytes | BTLE destination |
|---|---:|---:|
| Initiator address | `2..7` | `0x34`, `0x36`, `0x38` |
| Initiator address type | Header bit | `0x0c` bit 15 |
| Access address | `14..17` | `0x40`, `0x42` |
| Channel map | `30..34` | `0x44`, `0x46`, `0x48` |
| Connection interval | `24..25` | `0x80` |
| Supervision timeout | `28..29` | `0x82` |
| Slave latency | `26..27` | `0x84` |
| Window size | `21` | `0x1e4` |
| Window offset | `22..23` | `0x1e8` |
| Hop/SCA | `35` | packed into `0xf4` |

Firmware still performs connection validation and setup. The model does not
patch the validator to return success.

### Intentional omissions

- CRCInit bytes `18..20`.
- Full access-address validation.
- Advertiser-address matching.
- Reserved-bit validation.
- Full channel-map validation in hardware.
- Multiple connection contexts.
- Complete scheduling from latency/timeout/channel map.

### Simplification verdict

The loader is already narrow. Removing copied fields risks causing real setup to
reject or misconfigure the request. Use named constants later rather than
removing this behavior.

## 7. Removed board UID model

The former `read_board_uid_word()` helper and four synthetic SIM identity words
were removed after an A/B replay. `BOARD_GetMCUUid` remains a documented no-op
patch because its real implementation reads unmodeled SIM registers. Both known
callers initialize the UID buffer and length to zero before calling it:

- Controller address setup hashes an empty input and appends the firmware OUI,
  producing a deterministic fallback address.
- SMP key setup observes length zero and leaves keys unset. This matches the
  current pairing-disabled target, which responds with Pairing Failed.

The canonical replay still reaches ATT MTU and SMP failure with exact baseline
counts. Restore a real or synthetic UID only if pairing, privacy, signing,
bonding, or device-identity behavior enters scope.

## 8. Advertising and connection clocks

### Shared design

Both events use the same private `RadioEventClock` implementation. Each instance
contains:

- Current virtual basic-block time.
- One optional deadline.
- One pending-interrupt latch.

The two instances and latches remain independent because advertising completion
and connection anchors are armed and acknowledged by different controller
operations even though both use the same `Radio_0` exception.

`emulator/src/lib.rs` includes both deadlines in its next-basic-block hook. If
normal execution reaches the earlier deadline, it requests `Radio_0`. If the CPU
executes WFI first, it advances only the earlier clock and wakes the CPU.

### Advertising clock

LL command `0x40` arms the first event. Firmware acknowledgement of completion
bit `0x0002` at `0x10` arms the next interval. Command `0x41` cancels it.

This replaces the earlier accidental dependency on application TPM wakeups.

### Connection clock

One BLE 1.25 ms unit is represented by 4096 emulator basic-block ticks. An
accepted CONNECT_REQ arms the first anchor. Later central responses are armed
after real peripheral TX or handler completion.

The 4096 conversion is an emulation calibration, not a cycle-accurate claim.

### Why the generic interrupt clock cannot replace them

The emulator's normal interrupt model chooses an IRQ on a fixed/fuzzed interval.
It does not know whether advertising or a connection event is armed, does not
own BTLE result/FIFO state, and cannot preserve acknowledgement-gated rearming.
Using it for `Radio_0` could therefore deliver an interrupt before a radio
operation, packet, FIFO, or result exists. `target-nxp/config.yml` intentionally
keeps generic injection disabled for this reason.

The implementation has been simplified to one reusable clock type, but two
instances are the minimum state needed to preserve causal ordering across CPU
sleep. This is event scheduling, not a full timer peripheral model.

### Removal A/B result

On 2026-09-17, a temporary configuration removed deadline arming and treated a
generic round-robin Radio_0 interrupt every 5,000 basic blocks as the radio event
source. `input-217.bin` received 1,200 interrupts but never produced a modeled
ADV_IND, CONNECT_REQ, Empty PDU, LL response, or ATT MTU response.

The existing reusable TIMER/RTC models cannot be substituted directly: they are
nRF52-specific register/PPI peripherals and `target-nxp/config.yml` does not
instantiate them. A future generic scheduled-event facility could host the same
two BTLE deadlines, but it would move this state rather than eliminate it.

### Intentional omissions

- Automatic periodic anchors without explicit rearming.
- Queue of simultaneous radio operations.
- Channel selection/hopping.
- Slave latency and supervision timeout.
- Window widening and sleep-clock drift.
- Missed advertising/connection events.
- Real microsecond/cycle conversion.

### Simplification candidate

The structs duplicate deadline mechanics. They can share one private
`RadioDeadline` implementation while retaining two instances and independent
pending latches. This requires replay because WFI ordering is sensitive.

## 9. Removed models and legacy code

### TPM

The old counter/compare/IRQ model was removed. Application timers are outside
scope, and radio clocks no longer depend on TPM IRQ wakeups.

### PB1/PORTB/GPIO

The button model was removed. The documented post-configuration auto-start patch
replaces the application user action.

### Battery ADC

No ADC model exists. `BOARD_GetBatteryLevel` returns a fixed environmental value
in the hook.

### Generic `KW41Z` platform struct

The unused SVD-backed struct was removed on 2026-09-15. It had no active
constructor or platform selection. The active framework `Hardware` object still
uses its existing `NRF52` platform field for generic legacy MMIO plumbing; KW41Z
BLE behavior is invoked explicitly through the focused functions in this file
and the emulator deadline hooks.

Deleting the unused struct preserved the canonical MTU/SMP sequence. The current
minimal-patch baseline is 6,075,091 basic blocks, 8 interrupts, and 211 MMIO
values after restoring the real finite FLL settling delay.

The production-data write path is also not a peripheral model. After firmware
derives its deterministic fallback address, `NV_WriteHWParameters` returns
success directly from a four-byte ABI patch. The production-data read hook
remains because it must fill the missing structure with `0xff`; otherwise
zero-filled BSS is mistaken for a stored all-zero address.

## 10. Simplicity audit

### Keep

- Fixed register array: 2048 bytes and preserves firmware writes.
- W1C and global/detail relationships.
- Atomic RX materialization.
- FIFO cursor and occupancy clear.
- CONNECT_REQ loading.
- Stable UID.
- Two independent radio deadlines and pending latches.

### Safe readability changes

- Add named constants for active BTLE offsets and bits.
- Extract common deadline operations into a private helper type.
- Replace repeated register-index expressions with private helpers.

### Possible removals only after replay

- `clear_btle_register_bits()` if advertising disable becomes a dedicated
  peripheral operation and no caller remains.
- Scan-response support only if this target is permanently fixed to an image
  that never configures it. Keeping it is preferable because it is small and
  standards-relevant.
- UID only if replaced by an ABI-exact helper that supplies identical bytes.

### Do not simplify away

- Hardware status because directed exploration might guess it.
- FIFO framing because Python already has a complete PDU.
- Deadlines because fixed interrupts reach the same function.
- CONNECT_REQ fields because one retained seed currently passes.

## 11. Current limitations

The model proves sufficiency for one firmware image and path. It does not prove
full KW41Z accuracy for:

- Encrypted links or pairing success.
- Multiple simultaneous connections.
- Long-running periodic application behavior.
- Radio errors, collisions, hopping, or supervision timeout.
- Other KW41Z applications using different registers/peripherals.

Any scope expansion should add only source/disassembly-proven hardware behavior
and retain the canonical replay as a regression test.

No AES peripheral or shared software AES replacement is currently installed.
The target hook bypasses the absent LTC primitive because the validated link is
unencrypted and pairing success is outside scope. Crypto-related scope must add
a correct implementation rather than relying on this configuration.
