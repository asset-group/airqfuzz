# KW41Z Fatal/Error Function-Name Audit

## Database

Binary Ninja MCP queried:

`target-nxp/usbkw41z_kw41z_wireless_examples_bluetooth_heart_rate_sensor_bm.elf.bndb`

Audit date: September 24, 2026.

## Name Results

All Binary Ninja functions were searched by name for the requested substrings.

| Substring | Matches |
| --- | --- |
| `fatal` | None |
| `kernel_oops` | None |
| `halt` | None |
| `error` | `AttServer_SendErrorResponse` at `0x14d20`; `hci_le_generate_hw_error_event` at `0xb434` |

## Interpretation

`AttServer_SendErrorResponse` is normal ATT protocol behavior, not a fatal
sink. Binary Ninja reports callers from the ATT/GATT request handlers,
including unsupported opcode, read, write, prepare-write, execute-write, and
attribute-status paths. Its decompiled behavior forwards an ATT error response
through `att_SendData`.

`hci_le_generate_hw_error_event` constructs an HCI Hardware Error event, or a
vendor event for error code 5, and delivers it to the host. Binary Ninja found
no code references to this function in the linked KW41Z image. It is therefore
not useful as an exit hook for this firmware build.

Function-name matching alone must not determine exit-hook selection. Protocol
functions containing `error` frequently generate standards-valid negative
responses. Exit hooks should remain limited to proven assertion, panic, fault,
unhandled-interrupt, and termination sinks.
