#!/usr/bin/env bash
set -euo pipefail

usage() {
    echo "Usage: $0 <NXP-SDK.zip> [version-label]" >&2
    exit 2
}

[[ $# -ge 1 && $# -le 2 ]] || usage

archive=$(realpath "$1")
[[ -f "$archive" ]] || {
    echo "Archive not found: $archive" >&2
    exit 1
}

script_dir=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)
workspace=$(realpath "$script_dir/..")

manifest=$(unzip -Z1 "$archive" | awk '/_manifest\.xml$/ { print; exit }')
[[ -n "$manifest" ]] || {
    echo "No MCUXpresso *_manifest.xml found in $archive" >&2
    exit 1
}

manifest_text=$(mktemp)
trap 'rm -f "$manifest_text"' EXIT
unzip -p "$archive" "$manifest" > "$manifest_text"

sdk_version=$(sed -n 's/.*<ksdk id="[^"]*" name="[^"]*" version="\([^"]*\)".*/\1/p' "$manifest_text" | head -1)
manifest_name=$(sed -n 's/.*<ksdk:manifest[^>]*name="\([^"]*\)".*/\1/p' "$manifest_text" | head -1)
board=$(sed -n 's/.*<board[^>]*id="\([^"]*\)".*/\1/p' "$manifest_text" | head -1)
ble_version=$(unzip -Z1 "$archive" | sed -n 's#^middleware/wireless/bluetooth_\([^/]*\)/.*#\1#p' | sort -Vu | paste -sd, -)

[[ -n "$sdk_version" ]] || sdk_version="unknown"
[[ -n "$board" ]] || board="unknown-board"
[[ -n "$ble_version" ]] || ble_version="unknown"

default_label="sdk-${sdk_version}-${board}-ble-${ble_version}"
label=${2:-$default_label}
label=$(printf '%s' "$label" | tr -cs 'A-Za-z0-9._-' '-')
label=${label#-}
label=${label%-}
[[ -n "$label" ]] || {
    echo "Version label is empty after sanitization" >&2
    exit 1
}

destination="$workspace/versions/$label"
[[ ! -e "$destination" ]] || {
    echo "Destination already exists: $destination" >&2
    echo "Refusing to mix or overwrite SDK versions." >&2
    exit 1
}

mkdir -p "$destination/sdk"
echo "Extracting $(basename "$archive") to $destination/sdk"
unzip -q "$archive" -d "$destination/sdk"

archive_sha256=$(sha256sum "$archive" | awk '{print $1}')
archive_size=$(stat -c '%s' "$archive")
controller_paths=$(find "$destination/sdk" -type f -name 'lib_ble_kw41z_controller.a' -printf '%P\n' | sort)
host_paths=$(find "$destination/sdk" -type f -name 'lib_ble*host*cm0p.a' -printf '%P\n' | sort)
example_paths=$(find "$destination/sdk/boards" -type d -path '*/wireless_examples/bluetooth/heart_rate_sensor/bm' -printf '%P\n' 2>/dev/null | sort || true)

{
    echo "Imported UTC: $(date -u +'%Y-%m-%dT%H:%M:%SZ')"
    echo "Archive: $archive"
    echo "Archive filename: $(basename "$archive")"
    echo "Archive size: $archive_size"
    echo "Archive SHA-256: $archive_sha256"
    echo "Manifest: $manifest"
    echo "Manifest name: ${manifest_name:-unknown}"
    echo "SDK version: $sdk_version"
    echo "Board: $board"
    echo "Bluetooth middleware version(s): $ble_version"
    echo
    echo "Controller libraries:"
    printf '%s\n' "${controller_paths:-NOT FOUND}"
    echo
    echo "Host libraries:"
    printf '%s\n' "${host_paths:-NOT FOUND}"
    echo
    echo "Bare-metal Heart Rate Sensor examples:"
    printf '%s\n' "${example_paths:-NOT FOUND}"
} > "$destination/PROVENANCE.txt"

find "$destination/sdk" -type f \( -name 'lib_ble_kw41z_controller.a' -o -name 'lib_ble*host*cm0p.a' \) \
    -print0 | sort -z | xargs -0 -r sha256sum > "$destination/BLE_LIBRARY_SHA256SUMS.txt"

echo
cat "$destination/PROVENANCE.txt"

if [[ -z "$controller_paths" || -z "$host_paths" || -z "$example_paths" ]]; then
    echo >&2
    echo "Warning: one or more required KW41Z BLE components were not found." >&2
    exit 3
fi

echo
echo "Import complete: $destination"
