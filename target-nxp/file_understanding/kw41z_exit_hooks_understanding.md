# KW41Z Exit-Hook Selection

## Purpose

Hoedur exit hooks terminate the current fuzzing execution when firmware reaches
a known fatal sink. Reaching an exit hook is evidence of a crash, assertion,
unhandled interrupt, or semantic panic. It is not by itself proof of an
exploitable vulnerability; the triggering input and call path still require
triage.

The previous `target-nxp/config.yml` entry used `DbgConsole_Printf`. That
function is ordinary console output and can be reached during normal execution,
so it is not a valid security/failure sink and has been removed.

## Configured Hooks

### `panic`

- Address: `0x000272f4`.
- Source: `framework/Panic/Source/Panic.c`.
- Meaning: SDK/application semantic panic.
- Examples of callers in this image include task/event creation failures,
  timer initialization failure, BLE initialization failure, connection-manager
  failure, and advertising command failure.
- The current build uses `gUsePanic_c == 0`, so the function body returns rather
  than looping. Hooking its entry is still necessary because the callsite
  expresses the failure even though production panic storage is compiled out.

### `XcvrPanic`

- Address: `0x0001e0dc`.
- Source: `framework/XCVR/MKW41Z4/fsl_xcvr.c`.
- Meaning: fatal transceiver initialization/configuration error.
- The function invokes a registered panic callback or self-loops forever.
- The current image calls it from `XCVR_Init` when the radio identity is not a
  supported KW41Z revision.

### `__assertion_failed`

- Address: `0x00022c84`.
- Meaning: MCUXpresso SDK assertion failure.
- The implementation prints the assertion string, executes `BKPT #0`, and loops.
- Drivers using this sink include clock, GPIO, PORT, ADC, TPM, SPI, and TRNG
  validation paths.

### `HardFault_Handler + 0x1c`

- Function address: `0x0001d3fc`.
- Hook address: `0x0001d418`.
- Meaning: non-semihost Cortex-M hard fault.
- This image intentionally handles semihosting `BKPT 0xAB` and returns to the
  application. Hooking function entry would classify that supported recovery as
  a crash. Offset `0x1c` targets only the infinite loop reached when the faulting
  instruction is not the semihosting breakpoint.

### `DefaultISR`

- Address: `0x000004dc`.
- Meaning: unhandled peripheral interrupt.
- Multiple weak IRQ symbols alias this address. The implementation branches to
  itself forever, so reaching it means an interrupt was raised without an
  installed handler.
- Legitimate runtime-installed handlers, including the modeled Radio_0 path, do
  not execute this address.

### `_exit`

- Address: `0x00026358`.
- Meaning: embedded C runtime termination.
- The implementation is an unconditional self-loop. Hooking `_exit` also covers
  normal `exit()` completion without redundantly hooking both functions.

## Deliberately Excluded

- `DbgConsole_Printf`: ordinary output, not a failure sink.
- `Reset_Handler`: necessarily reached during every normal boot.
- `NMI_Handler`: this board overrides it to disable the NMI pin and then returns;
  it is not a terminal handler.
- `SVC_Handler`, `PendSV_Handler`, and `SysTick_Handler`: exception handlers may
  participate in scheduler/platform behavior and were not proven malicious
  sinks for this image.
- `exit`: eventually reaches `_exit`; adding both provides no extra signal.
- BLE protocol failures such as pairing rejection or connection timeout: these
  are standards-valid state-machine outcomes, not firmware crashes.

## Validation Rule

The canonical standalone replay must still reach the complete advertising,
connection, LL control, ATT MTU response, and SMP Pairing Failed path without an
exit hook. Any new exit-hook report should retain the hook name, PC, triggering
input, and call trace for later vulnerability triage.

Validated with `target-nxp/good_input/input-217.bin` and
`target-nxp/hook_without_fuzzer.rs`. The replay reached the complete expected
path with 6,075,091 basic blocks, 8 causal interrupts, and 211 MMIO inputs. All
six exit-hook symbols resolved, and none was executed. The validation log is
`/tmp/kw41z-exit-hooks-validation.log`.
