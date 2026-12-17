# aIRQFuzz: NXP KW41Z BLE

This branch contains the aIRQFuzz emulation and fuzzing setup for NXP KW41Z Bluetooth Low Energy firmware. It covers the USB-KW41Z Heart Rate Sensor example built with MCUXpresso SDK 2.2.3 and an older SDK 2.2.0 build. The latter uses NXP Bluetooth middleware 1.2.6; SDK 2.2.3 uses middleware 1.2.9.

The implementation supports guided firmware exploration, standalone replay of saved inputs, and live packet exchange with the U-Fuzz BLE engine. The firmware, configuration, hooks, peripheral model, seed inputs, reference basic-block paths, and build provenance are included in this branch.

## Contents

- `target-nxp/`: SDK 2.2.3 firmware, configuration, hooks, representative seeds, and fuzzing records.
- `target-nxp-multiversion/`: SDK 2.2.0 firmware and provenance, hooks, configuration, seeds, and version-specific scripts.
- `peripherals/src/kw41z.rs`: KW41Z radio and event state used by the emulation.
- `emulator/src/hooks/custom/common_unix.rs`: Unix hook helpers, BLE packet conversion, and U-Fuzz transport.
- `emulator/src/ufuzz_feedback.rs`: path-feedback exchange for U-Fuzz.
- `run-input-nxp*.sh`, `fuzz-nxp*.sh`: replay and exploration entry points.
- `scripts/crash_detector.py`: crash and exit-hook report receiver.

The SDK archives and extracted full SDK trees are excluded from Git because of their size and licensing. The checked-in ELF/BIN artifacts and `BUILD_PROVENANCE.txt` preserve the exact build identities and hashes. To rebuild the historical SDK 2.2.0 firmware, obtain the corresponding USB-KW41Z SDK archive from NXP and follow `target-nxp-multiversion/README.md` and its import/build scripts.

## Environment and build

The emulator was developed for Ubuntu 24.04. Install the project prerequisites and build the Rust workspace:

```bash
./requirements.sh
source venv/bin/activate
cargo build --release --bin hoedur-arm
```

The SDK 2.2.0 firmware rebuild additionally requires the NXP MCUXpresso IDE 24.12.148 toolchain and the matching SDK archive. Build provenance and hashes are recorded separately for each firmware under its target directory.

## Firmware and seeds

| Target directory | Firmware | Representative input |
| --- | --- | --- |
| `target-nxp/` | SDK 2.2.3, BLE middleware 1.2.9 (`nxp-ble.elf`, `nxp-ble.bin`) | `good_input/input-217.bin` |
| `target-nxp-multiversion/` | SDK 2.2.0, BLE middleware 1.2.6 (`nxp-ble.elf`, `nxp-ble.bin`) | `good_input/input-sdk220-default-full-path.bin` |

The `unique_basic_block_vec_ref.txt` files are the reference paths for the representative baseline inputs. Keep each target's firmware, config, hook, input, and reference path together when reproducing its results.

## Emulation exploration

The exploration scripts generate corpus archives under each target's `runs/` directory and write `log-fuzzing.txt` in the target directory:

```bash
./fuzz-nxp-ble.sh
./fuzz-nxp-multiversion.sh
```

The scripts use `hook.rs`, which includes U-Fuzz communication. Start the BLE fuzzer/bridge service before exploration. The NXP hook uses the configured local ZeroMQ endpoint; the emulator and fuzzer must agree on the endpoint and protocol. Preserve the generated corpus archive and logs as experiment outputs. Extract an archive to inspect individual inputs, for example:

```bash
tar --zstd -xf target-nxp/runs/Hoedur.corpus.tar.zst -C target-nxp/runs
```

## Replay a saved input

The regular replay scripts select `hook_without_fuzzer.rs`, so replay does not require the U-Fuzz process:

```bash
./run-input-nxp.sh ./target-nxp/good_input/input-217.bin
./run-input-nxp-multiversion.sh ./target-nxp-multiversion/good_input/input-sdk220-default-full-path.bin
```

Use the loop scripts to repeatedly replay an input. They select the fuzzing hook and therefore require the live fuzzer service:

```bash
./run-input-nxp-loop.sh ./target-nxp/good_input/input-217.bin
./run-input-nxp-multiversion-loop.sh ./target-nxp-multiversion/good_input/input-sdk220-default-full-path.bin
```

To replay a different input, pass its path as the first argument. For standalone analysis, keep the no-fuzzer hook selected in the relevant script; for mutation-driven runs, use the fuzzing hook and start the fuzzer first.

## U-Fuzz BLE fuzzing

The U-Fuzz BLE engine runs separately (the experiment used the `airqfuzz` Docker container). Build or obtain the BLE engine as documented by [U-Fuzz](https://github.com/asset-group/U-Fuzz), enable BLE mutation and optimization in its BLE configuration, and start its BLE realtime fuzzer. Then run one target exploration script above. The `hook.rs` files exchange packets and feedback with U-Fuzz; `hook_without_fuzzer.rs` is for normal emulation only.

Run one BLE fuzzer instance at a time because the engine binds local communication ports. The exact endpoint and port settings are defined in the hook and U-Fuzz configuration; do not change one side without matching the other. `scripts/crash_detector.py` receives crash/exit-hook notifications when configured in the experiment. Keep its logs and the U-Fuzz logs with the corresponding corpus and target version.

## Reproduction checklist

For each firmware version, record and retain:

1. Firmware ELF and BIN and their SHA-256 values.
2. The target `config.yml`, active hook, representative input, and `unique_basic_block_vec_ref.txt`.
3. Emulator and U-Fuzz revisions/configuration, runtime logs, and the generated corpus archive.
4. Crash detector output and any packet capture produced by U-Fuzz.
5. For SDK 2.2.0 rebuilds, the SDK archive provenance, manifest, middleware version, and library hashes.

The per-target `progress_log.txt`, version README, provenance file, and `file_understanding/` notes document implementation decisions and target-specific details.

## License and citation

This branch retains the repository license and citation information. See `LICENSE` and the upstream aIRQFuzz paper references in the BLE and Zigbee project documentation.
