#!/usr/bin/env bash
set -euo pipefail

script_dir=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)
workspace=$(realpath "$script_dir/..")
version_root="$workspace/versions/sdk-2.2.0-usbkw41z_kw41z-ble-1.2.6"
project="$version_root/project"
release="$project/Release"
toolchain="/usr/local/mcuxpressoide-24.12.148/ide/plugins/com.nxp.mcuxpresso.tools.linux_24.12.0.202407110909/tools/bin"
artifact="usbkw41z_kw41z_wireless_examples_bluetooth_heart_rate_sensor_bm.axf"

"$script_dir/assemble-sdk-2.2.0-project.py"

PATH="$toolchain:$PATH" make -C "$release" clean
PATH="$toolchain:$PATH" make -C "$release" -j"$(nproc)" all

cp "$release/$artifact" "$workspace/nxp-ble.elf"
"$toolchain/arm-none-eabi-objcopy" -O binary "$workspace/nxp-ble.elf" "$workspace/nxp-ble.bin"
cp "$workspace/nxp-ble.elf" "$version_root/nxp-ble.elf"
cp "$workspace/nxp-ble.bin" "$version_root/nxp-ble.bin"

echo
"$toolchain/arm-none-eabi-size" "$workspace/nxp-ble.elf"
sha256sum "$workspace/nxp-ble.elf" "$workspace/nxp-ble.bin"

