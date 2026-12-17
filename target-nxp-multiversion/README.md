# KW41Z Multi-Version Firmware Workspace

This directory is reserved for versioned NXP KW41Z firmware used by AirQFuzz.
It intentionally does not modify `target-nxp/` until an older SDK archive has
been acquired, identified, and built successfully.

The verified SDK 2.2.0 build artifacts are now available as:

- `nxp-ble.elf`
- `nxp-ble.bin`

Rebuild them with `./target-nxp-multiversion/scripts/build-sdk-2.2.0.sh`.

## Target Version

The first historical target should be the USB-KW41Z bare-metal Bluetooth Heart
Rate Sensor from the MCUXpresso SDK 2.2.x line:

1. **Primary vulnerable candidate:** MCUXpresso SDK 2.2.0 for USB-KW41Z.
   Historical NXP reports show BLE middleware 1.2.6 and 1.2.7 in SDKs carrying
   the 2.2.0 label, so the archive manifest and library hashes must decide which
   build was obtained.
2. **Version-boundary candidate:** MCUXpresso SDK 2.2.1 for USB-KW41Z. The
   SweynTooth paper labels KW41Z SDK 2.2.1 as affected, while NXP identifies a
   2.2.1 release dated 2019-11-28 as the mitigation. This may indicate an SDK
   package updated or republished under the same public version. Preserve the
   archive timestamp, manifest, and hashes so the builds are not confused.
3. **Patched control:** the locally installed SDK 2.2.3 archive, which contains
   Bluetooth LE software 1.2.9 and explicitly documents SweynTooth fixes.

Prefer USB-KW41Z over FRDM-KW41Z because the current emulation target uses the
USB-KW41Z board. If only the FRDM-KW41Z archive is available, retain it as a
secondary source; its controller library may still be useful, but board startup
and application code must not be assumed identical.

## Obtaining the Archive

NXP SDK Builder currently requires an NXP account for historical release and
package access. In SDK Builder:

1. Sign in with an NXP account.
2. Select `USB-KW41Z`.
3. Select SDK `2.2.0` first, then `2.2.1` if both are available.
4. Include the Bluetooth wireless middleware and examples.
5. Include the bare-metal Bluetooth Heart Rate Sensor example.
6. Download the complete SDK ZIP without renaming it.
7. Place it in `target-nxp-multiversion/downloads/`.

Expected historical names may resemble:

- `SDK_2_2_0_USB-KW41Z.zip`
- `SDK_2_2_1_USB-KW41Z.zip`
- `SDK_2_2_0_FRDM-KW41Z.zip`

The filename alone is not trusted. `scripts/import-sdk.sh` reads the manifest,
detects the Bluetooth middleware version, computes SHA-256, and preserves the
original archive as the provenance source.

## Importing a Download

```bash
./target-nxp-multiversion/scripts/import-sdk.sh \
  ./target-nxp-multiversion/downloads/SDK_2_2_0_USB-KW41Z.zip
```

The importer creates a version directory under `versions/` containing:

- the complete extracted SDK;
- `PROVENANCE.txt` with archive hash, manifest, SDK version, board, BLE version,
  and controller/host library paths;
- the untouched archive path used for the import.

After import, generate the MCUXpresso project for:

```text
boards/usbkw41z_kw41z/wireless_examples/bluetooth/heart_rate_sensor/bm
```

Build both ELF and raw BIN artifacts. Keep the original static Bluetooth host
and controller libraries because the vulnerable behavior is primarily inside
the precompiled controller library rather than the example application source.

## Layout

```text
target-nxp-multiversion/
├── acquisition_log.md
├── BUILD_PROVENANCE.txt
├── downloads/              # Original account-downloaded archives; ignored by Git
├── nxp-ble.bin
├── nxp-ble.elf
├── scripts/build-sdk-2.2.0.sh
├── scripts/import-sdk.sh
└── versions/               # Extracted, versioned SDK trees; ignored by Git
```

Do not overwrite one SDK version with another. Each archive must retain its own
hash, manifest, source tree, libraries, ELF, BIN, Binary Ninja database, hook,
configuration, corpus, and progress log.
