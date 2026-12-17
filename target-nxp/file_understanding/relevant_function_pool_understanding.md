# Relevant Radio/Protocol Function Pool

## Purpose

`target-nxp/relevant_function_pool.txt` defines the static function denominator
for radio- and BLE-protocol-focused coverage. It intentionally does not measure
coverage across the complete firmware, because board initialization,
application profiles, libc, and unrelated peripherals would dilute the metric.

## Generic Selection Rule

The pool uses semantic component ownership rather than architecture-specific
function-name keywords. A function is included only when it is:

1. Present as executable code in the final firmware ELF.
2. Linked from a component that implements one of these generic layers:
   - Radio/transceiver driver.
   - Link-layer hardware interface.
   - BLE controller and Link Layer.
   - HCI command, event, and transport processing.
   - L2CAP.
   - ATT and GATT.
   - GAP.
   - SMP and BLE security state.
   - Controller/host task entry points that dispatch those protocols.

This rule can be applied to NXP, Zephyr, or another framework by mapping its
components into the same protocol-layer categories. It does not require the
frameworks to use the same function names or internal architecture.

## Exclusions

The pool excludes:

- Application profiles and services such as heart-rate and battery services.
- Board, GPIO, ADC, flash, button, and clock initialization.
- FSCI and vendor-specific management commands.
- BR/EDR compatibility and Direct Test Mode helpers.
- BLE Mesh filtering that is unrelated to this BLE peripheral target.
- Debug, logging, and capture helpers.
- Generic OS, allocator, memory, and C runtime functions.
- Standalone cryptographic primitives.

Protocol-owned security orchestration remains included. For example, SMP
pairing state and `sm_crypto.o` functions are included, while a generic AES
library implementation is not. This prevents an implementation with a large
generic runtime or crypto library from receiving an artificially larger
coverage denominator.

## Generation

`target-nxp/generate_relevant_function_pool.py` combines:

- Text symbols from `target-nxp/nxp-ble.elf`.
- Executable `.text*` ownership from the MCUXpresso linker map.
- A category mapping for the linked BLE controller/host archives and XCVR
  objects.

Using the linker map is necessary because much of the NXP controller and host
stack is supplied as precompiled libraries. Source-directory scanning alone
would omit most LL, HCI, L2CAP, ATT/GATT, GAP, and SMP functions.

The generator rejects non-executable map sections, zero-sized symbols,
duplicate address/name pairs, and excluded components. The output contains the
address, size, category, function name, owning component, and inclusion reason.

## Current Result

The current pool contains 1,304 unique compiled functions. It includes verified
milestones such as:

- `ll_handle_adv_intr`
- `ll_process_rx_packet`
- `ll_process_ll_pdu`
- `llh_isr_handler`
- `Controller_TaskHandler`
- `Host_TaskHandler`
- L2CAP receive/dispatch functions
- `AttServer_SendExchangeMtuResponse`
- GATT server processing
- GAP pairing handling
- SMP packet build/unpack functions
- `XCVR_Init`

## Comparison Guidance

For comparisons with another framework:

1. Apply the same semantic categories and exclusions.
2. Intersect the selected components with functions actually linked into that
   firmware image.
3. Report both absolute covered functions and percentage of the relevant pool.
4. Report category-level coverage so a large host stack cannot hide weak radio
   or Link Layer exploration.
5. Keep coverage membership separate from exploration weights. A function may
   belong in the coverage denominator without deserving a high guidance weight.

This file is a static semantic pool. Some compiled functions may be unreachable
under the selected peripheral role or build configuration. If strict reachable
coverage is required, derive a second pool by applying call-graph reachability
from radio IRQ, controller task, HCI receive, host task, and protocol dispatch
roots. The static pool should remain available so reachability filtering is
transparent rather than silently changing the denominator.
