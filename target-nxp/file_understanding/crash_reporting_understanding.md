# Crash and Exit-Hook Reporting

## Short Answer

There are three different classification layers, and they do not currently
agree:

1. **Hoedur's native corpus classification distinguishes them.** A fatal CPU
   exception, non-executable jump, or ROM write is a `Crash`; an `ExitHook` is
   categorized as `Exit`, not `Crash`.
2. **The legacy `crash_detector.py` collapses every UDP datagram into a generic
   `Crash` log section.** The payload still contains `Stop:Crash...` or
   `Stop:ExitHook`, so a human can distinguish them, but the heading/counting
   logic does not.
3. **U-Fuzz's UDP listener can distinguish literal `Crash` and `exithook`
   messages in its packet capture.** However, the historical emulator reference
   sent exit-hook details only to `crash_detector.py`, not `exithook` to U-Fuzz.

The active `emulator/src/lib.rs` currently sends no UDP stop notifications at
all. The notification code exists only in `target-nxp/lib_reference.rs`.

## Active Hoedur Behavior

The active emulator records the following stop reasons internally:

- Fatal CPU exception: `StopReason::Crash { pc, ra, exception }`.
- Execution from non-executable memory: `StopReason::NonExecutable`.
- Write to ROM: `StopReason::RomWrite`.
- Configured exit hook: `StopReason::ExitHook`.
- Emulator/QEMU panic: `StopReason::Panic`.

`hoedur/src/coverage.rs` reports only `Crash`, `NonExecutable`, and `RomWrite`
as crashes. `ExitHook` is explicitly not a crash. `fuzzer/src/corpus.rs` stores
the first group in the `crash` corpus category and stores `ExitHook` in the
`exit` category.

The active `Emulator::stop()` only stores the stop reason and requests QEMU to
stop. It does not create a UDP socket or notify ports 6666/9000. Consequently,
the currently running target will not automatically reach either
`crash_detector.py` or U-Fuzz when an exit hook or crash occurs.

## Historical Reference Behavior

`target-nxp/lib_reference.rs` contains the older UDP integration.

### Real crash/fatal exception

For `StopReason::Crash`, it sends:

- A detailed message such as
  `Stop:Crash at PC=..., RA=..., Exception=...` to UDP port **6666**.
- The literal string `Crash` to UDP port **9000**.

The first message is intended for `scripts/crash_detector.py`. The second is
intended for U-Fuzz's `udp_command_listener()`.

The reference `handle_exception()` also sends an additional literal `Crash` to
port 6666 after calling `stop(StopReason::Crash)`. A single fatal exception can
therefore produce two detector entries: one detailed and one generic.

### Exit hook

For `StopReason::ExitHook`, it sends:

- The literal string `Stop:ExitHook` to UDP port **6666**.
- Nothing to port 9000; the U-Fuzz notification block is commented out.

Therefore the legacy Python detector sees the exit hook, but U-Fuzz does not
receive the `exithook` command from this reference implementation.

### Other terminal conditions

`NonExecutable`, `RomWrite`, and `Panic` also send descriptive messages to port
6666 and literal `Crash` messages to port 9000. Note that active Hoedur does not
classify `StopReason::Panic` as a corpus crash even though the historical UDP
integration notified external tools as if it were one.

## U-Fuzz Behavior

`U-Fuzz/src/ble_realtime_fuzzer.cpp` starts `udp_command_listener()` on
`127.0.0.1:9000`.

- Message `Crash` calls `CrashCallback_modified(false, "Crash")` and writes a
  packet-log/capture marker named `Crash`.
- Message `exithook` calls the same callback but writes a marker named
  `exithook`.
- Any other message is parsed as a numeric path-difference value.

The callback prints the generic text `[Crash] Crash detected at state ...` for
both `Crash` and `exithook`. The console text is therefore ambiguous, but the
packet capture marker remains distinct. `scripts/analyse_log.py` separately
counts capture comments containing `Crash` and `exithook`.

The BLE realtime fuzzer does not send notifications to port 6666. It only
listens on port 9000. The Python crash detector is expected to receive its UDP
messages directly from the emulator-side code.

## `crash_detector.py` Behavior

`scripts/crash_detector.py` listens on `127.0.0.1:6666`. For every received UDP
datagram, regardless of its text, it:

1. Prints `Fuzzer Signal`.
2. Preserves the received text as `crash_reason`.
3. Adds the generic heading `[------------------------------Crash------------------------]`.
4. Appends the timestamp and reason to both log files.

It does not parse `Stop:Crash`, `Stop:ExitHook`, `Stop:RomWrite`, or any other
category. Under the historical integration, both a crash and an exit hook are
therefore logged under the generic Crash heading. They remain distinguishable
only by the preserved reason string.

The detector was cleaned up for the KW41Z target. It now derives the repository
root from `scripts/crash_detector.py`, creates missing directories, and writes
session files beneath:

- `target-nxp/crash-log/timestamp_log/`
- `target-nxp/crash-log/crash_log/`

The timestamp file records each UTC event time and preserved reason. The crash
file retains the generic Crash heading plus the same time and reason. The old
hardcoded `target-zigbee` paths, unexpanded `~`, subprocess orchestration, and
commented legacy code were removed.

## Current End-to-End Result

| Event | Native Hoedur category | Active UDP 6666 | Active UDP 9000 |
|---|---|---|---|
| Fatal CPU exception | Crash | `Stop:Crash...` once | `Crash` |
| Non-executable jump | Crash | `Stop:NonExecutable...` once | `Crash` |
| ROM write | Crash | `Stop:RomWrite...` once | `Crash` |
| Configured exit hook | Exit | `Stop:ExitHook` once | `exithook` |
| Emulator panic | Exit/non-crash | `Stop:Panic` once | `Crash` |

The active implementation is `emulator/src/ufuzz_feedback.rs`. It is enabled
only when `target-nxp/hook.rs` calls
`common::enable_ufuzz_feedback("target-nxp/unique_basic_block_vec_ref.txt")`.
The standalone `target-nxp/hook_without_fuzzer.rs` does not enable it.

Notifications are emitted from `post_run`, after the final stop reason is
known, rather than from both `stop()` and `handle_exception()`. This removes the
legacy duplicate fatal-exception message. A terminal result sends only its
terminal command; it does not additionally send a numeric path score that would
advance/reset U-Fuzz twice.

Non-terminal input executions send one numeric path-difference message to UDP
9000. The initial empty-input bootstrap run is excluded from optimizer feedback,
but a terminal crash during bootstrap is still reported.

## Remaining Detector Limitation

`scripts/crash_detector.py` still uses a generic Crash heading for every UDP
6666 datagram. Classification remains available in the preserved reason text,
so `Stop:ExitHook` is distinguishable from `Stop:Crash...`, but the heading can
be improved later without changing the emulator protocol.
