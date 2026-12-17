#!/usr/bin/env python3

from pathlib import Path
import shutil
import sys


ROOT = Path(__file__).resolve().parents[2]
VERSION_ROOT = ROOT / "target-nxp-multiversion/versions/sdk-2.2.0-usbkw41z_kw41z-ble-1.2.6"
SDK = VERSION_ROOT / "sdk"
TEMPLATE = ROOT / "target-nxp/usbkw41z_kw41z_wireless_examples_bluetooth_heart_rate_sensor_bm"
PROJECT = VERSION_ROOT / "project"
BLUETOOTH = SDK / "middleware/wireless/bluetooth_1.2.6"
FRAMEWORK = SDK / "middleware/wireless/framework_5.3.6"
BOARD = SDK / "boards/usbkw41z_kw41z/wireless_examples/bluetooth/heart_rate_sensor"
DEVICE = SDK / "devices/MKW41Z4"


def source_for(relative: Path) -> Path | None:
    top = relative.parts[0]
    remainder = Path(*relative.parts[1:])
    name = relative.name

    if top == "CMSIS":
        candidates = [SDK / "CMSIS/Include" / name, DEVICE / name]
    elif top == "board":
        candidates = [BOARD / "bm" / remainder]
    elif top == "drivers":
        candidates = [DEVICE / "drivers" / remainder]
    elif top == "utilities":
        candidates = [DEVICE / "utilities" / remainder]
    elif top == "startup":
        candidates = [DEVICE / "gcc" / remainder]
    elif top == "bluetooth":
        candidates = [BLUETOOTH / remainder]
    elif top == "framework":
        adjusted = Path("Common", *remainder.parts[1:]) if remainder.parts[0] == "common" else remainder
        candidates = [FRAMEWORK / adjusted]
        if remainder.parts[:2] == ("SerialManager", "Source"):
            candidates.append(FRAMEWORK / "SerialManager/Source" / name)
    elif top == "libs":
        candidates = [
            BLUETOOTH / "controller/lib" / name,
            BLUETOOTH / "host/lib" / name,
            FRAMEWORK / "SecLib" / name,
        ]
    elif top == "source":
        if remainder.parts[0] == "common":
            candidates = [BLUETOOTH / "application" / remainder]
        else:
            candidates = [BOARD / "bm" / name, BOARD / name]
    else:
        return None

    return next((candidate for candidate in candidates if candidate.is_file()), None)


def copy_build_metadata(configuration: str) -> None:
    source_root = TEMPLATE / configuration
    destination_root = PROJECT / configuration
    for source in source_root.rglob("*"):
        if not source.is_file():
            continue
        if source.name != "makefile" and source.suffix != ".mk" and source.name != "MKW41Z512xxx4_connectivity.ld":
            continue
        destination = destination_root / source.relative_to(source_root)
        destination.parent.mkdir(parents=True, exist_ok=True)
        shutil.copy2(source, destination)


def main() -> int:
    if not PROJECT.exists():
        shutil.copytree(
            TEMPLATE,
            PROJECT,
            ignore=shutil.ignore_patterns("Debug", "Release", "*.axf", "*.elf", "*.bin", "*.map", "*.o", "*.d", "*.su"),
        )
    copy_build_metadata("Debug")
    copy_build_metadata("Release")

    replaced = 0
    unresolved: list[Path] = []
    relevant_suffixes = {".c", ".h", ".S", ".s", ".ld", ".a"}
    for destination in PROJECT.rglob("*"):
        if not destination.is_file() or destination.suffix not in relevant_suffixes:
            continue
        if "Debug" in destination.parts or "Release" in destination.parts:
            continue
        relative = destination.relative_to(PROJECT)
        source = source_for(relative)
        if source is None:
            if relative == Path("source/semihost_hardfault.c"):
                continue
            unresolved.append(relative)
            continue
        shutil.copy2(source, destination)
        replaced += 1

    if unresolved:
        print("Unresolved SDK mappings:", file=sys.stderr)
        for relative in unresolved:
            print(f"  {relative}", file=sys.stderr)
        return 2

    old_project_path = '/home/asset/MCUXpresso_24.12.148/workspace/usbkw41z_kw41z_wireless_examples_bluetooth_heart_rate_sensor_bm'
    for configuration in ("Debug", "Release"):
        for build_file in (PROJECT / configuration).rglob("*"):
            if not build_file.is_file() or (build_file.name != "makefile" and build_file.suffix != ".mk"):
                continue
            text = build_file.read_text()
            text = text.replace(old_project_path, str(PROJECT))
            if build_file.name in {"makefile", "sources.mk"} and build_file.parent == PROJECT / configuration:
                text = "\n".join(
                    line
                    for line in text.splitlines()
                    if "framework/SerialManager/Source/I2C_Adapter" not in line
                    and "framework/SerialManager/Source/SPI_Adapter" not in line
                ) + "\n"
            build_file.write_text(text)

    print(f"Created {PROJECT}")
    print(f"Replaced {replaced} source, header, linker, and library files from SDK 2.2.0")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
