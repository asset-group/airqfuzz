# SDK 2.2.0 Pairing-Enabled Variant

This variant is built from the preserved SDK 2.2.0 USB-KW41Z bare-metal heart
rate sensor project. The only application-policy source change is:

```c
#define gAppUsePairing_d 1
```

The default SDK example uses `gAppUsePairing_d 0` and therefore responds to an
SMP Pairing Request with Pairing Failed reason `0x05` (Pairing Not Supported).
This separate variant enables the example's existing pairing code so emulation
can be validated through an actual SMP Pairing Response without patching a
runtime branch. Bonding and privacy remain disabled exactly as in the default
example. The original header is preserved as `app_preinclude.h_Duplicate`.

`hook.rs` retains the same target style and hardware substitutions as the
default SDK 2.2.0 hook. Only firmware-layout-dependent XCVR, clock, and
application auto-start addresses are remapped for this ELF. Controller-library
FIFO return addresses remain unchanged.

The reproducible milestone input is:

```text
good_input/input-547-sm-pairing-rsp.bin
```

It reaches advertising, CONNECT_REQ, Empty PDU, LL version/feature/length
exchange, ATT MTU response, and SMP Pairing Response. The hook still bypasses
the unimplemented LTC AES hardware leaf, so this variant is validated only
through Pairing Response. Pairing Confirm, encryption, privacy, signing, and
other cryptographic behavior require replacing that AES bypass with a faithful
LTC AES-128 primitive.
