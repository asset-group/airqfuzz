#!/usr/bin/env python3

import argparse
import collections
import hashlib
import pathlib
import re
import subprocess
from dataclasses import dataclass


TEXT_SYMBOL_TYPES = frozenset("TtWw")


@dataclass(frozen=True)
class Function:
    address: int
    size: int
    symbol_type: str
    name: str


def file_sha256(path: pathlib.Path) -> str:
    digest = hashlib.sha256()
    with path.open("rb") as file_handle:
        for chunk in iter(lambda: file_handle.read(1024 * 1024), b""):
            digest.update(chunk)
    return digest.hexdigest()


def read_elf_functions(elf_path: pathlib.Path) -> dict[tuple[int, str], Function]:
    output = subprocess.check_output(
        ["arm-none-eabi-nm", "-n", "-S", "--defined-only", str(elf_path)],
        text=True,
    )
    functions: dict[tuple[int, str], Function] = {}
    for line in output.splitlines():
        fields = line.split(maxsplit=3)
        if len(fields) != 4 or fields[2] not in TEXT_SYMBOL_TYPES:
            continue
        address = int(fields[0], 16) & ~1
        size = int(fields[1], 16)
        name = fields[3]
        if size == 0 or name.startswith(".text"):
            continue
        functions[(address, name)] = Function(address, size, fields[2], name)
    return functions


def classify_owner(owner: str) -> tuple[str, str] | None:
    normalized = owner.replace("\\", "/")
    member_match = re.search(r"\.a\(([^)]+)\)$", normalized)
    member = member_match.group(1) if member_match else pathlib.PurePosixPath(normalized).name

    if "lib_ble_kw41z_controller.a(" in normalized:
        if member in {"lec_hci_br_edr_commands.o", "lec_hci_le_vendor_commands.o"}:
            return None
        if member.startswith(("ll.", "ll_", "llh_", "llf_")):
            return "CONTROLLER_LINK_LAYER", "BLE controller LL/LLH implementation"
        if member.startswith("hci_td"):
            return "HCI_CONTROLLER_TRANSPORT", "controller-side HCI transport and delivery"
        if member.startswith("lec_hci"):
            return "HCI_CONTROLLER", "BLE HCI command, event, and parameter handling"
        if member == "bt_le_bluetooth.o":
            return "CONTROLLER_CORE", "BLE controller initialization and top-level dispatch"
        if member == "platform_rf_driver.o":
            return "RADIO_DRIVER", "controller radio-driver interface"
        if member == "platform_llh_interface.o":
            return "RADIO_LL_INTERFACE", "link-layer hardware interface"
        return None

    if "lib_ble_4-2_host_peripheral_cm0p.a(" in normalized:
        if member == "sm_debug.o":
            return None
        category_prefixes = (
            ("att", "ATT", "Attribute Protocol implementation"),
            ("gatt", "GATT", "Generic Attribute Profile implementation"),
            ("gap", "GAP", "Generic Access Profile implementation"),
            ("l2ca", "L2CAP", "Logical Link Control and Adaptation Protocol"),
            ("sm_", "SMP", "Security Manager Protocol and pairing state machine"),
        )
        for prefix, category, reason in category_prefixes:
            if member.startswith(prefix):
                return category, reason
        if member == "hci_commands.o":
            return "HCI_HOST", "host-side HCI command generation"
        if member == "host_hl_task.o":
            return "HOST_CORE", "BLE host protocol dispatch task"
        if member == "device_db.o":
            return "SECURITY_DATABASE", "BLE peer/security state used by GAP and SMP"
        return None

    if "/framework/XCVR/MKW41Z4/" in normalized and member in {
        "fsl_xcvr.o",
        "fsl_xcvr_trim.o",
        "ifr_radio.o",
    }:
        return "RADIO_XCVR", "KW41Z RF transceiver configuration and calibration"

    if "/bluetooth/hci_transport/" in normalized:
        return "HCI_TRANSPORT", "host-controller transport implementation"

    if member in {"ble_controller_task.o", "ble_host_tasks.o", "ble_init.o"}:
        return "STACK_INTEGRATION", "controller/host task entry and BLE stack initialization"

    return None


def normalize_owner(owner: str) -> str:
    normalized = owner.replace("\\", "/")
    archive_match = re.search(r"([^/]+\.a\([^)]+\))$", normalized)
    if archive_match:
        return archive_match.group(1)
    project_marker = "usbkw41z_kw41z_wireless_examples_bluetooth_heart_rate_sensor_bm/"
    if project_marker in normalized:
        return normalized.split(project_marker, 1)[1]
    return normalized.removeprefix("./")


def include_function(function: Function, category: str) -> bool:
    lowered_name = function.name.lower()
    if category == "CONTROLLER_CORE" and function.name.startswith(("MWS_", "Controller_Mesh")):
        return False
    if function.name == "Controller_SetDTMBaudrate":
        return False
    if any(token in lowered_name for token in ("vendor", "dtm", "br_edr", "test")):
        return False
    return True


def read_map_owners(
    map_path: pathlib.Path,
    elf_functions: dict[tuple[int, str], Function],
) -> dict[tuple[int, str], str]:
    section_owner_pattern = re.compile(
        r"^\s+(\.\S+)\s+0x[0-9a-fA-F]+\s+0x[0-9a-fA-F]+\s+(.+?(?:\.a\([^)]+\)|\.o))\s*$"
    )
    section_name_pattern = re.compile(r"^\s+(\.\S+)\s*$")
    wrapped_owner_pattern = re.compile(
        r"^\s+0x[0-9a-fA-F]+\s+0x[0-9a-fA-F]+\s+(.+?(?:\.a\([^)]+\)|\.o))\s*$"
    )
    symbol_pattern = re.compile(r"^\s+0x([0-9a-fA-F]+)\s+([^\s=]+)\s*$")

    owners: dict[tuple[int, str], str] = {}
    current_owner: str | None = None
    pending_section: str | None = None
    for line in map_path.read_text(errors="replace").splitlines():
        direct_owner_match = section_owner_pattern.match(line)
        if direct_owner_match:
            section_name = direct_owner_match.group(1)
            current_owner = direct_owner_match.group(2) if section_name.startswith(".text") else None
            pending_section = None
            continue

        section_name_match = section_name_pattern.match(line)
        if section_name_match:
            pending_section = section_name_match.group(1)
            current_owner = None
            continue

        wrapped_owner_match = wrapped_owner_pattern.match(line)
        if wrapped_owner_match:
            current_owner = (
                wrapped_owner_match.group(1)
                if pending_section is not None and pending_section.startswith(".text")
                else None
            )
            pending_section = None
            continue

        symbol_match = symbol_pattern.match(line)
        if not symbol_match or current_owner is None:
            continue
        key = (int(symbol_match.group(1), 16) & ~1, symbol_match.group(2))
        if key in elf_functions:
            owners[key] = current_owner
    return owners


def write_pool(
    output_path: pathlib.Path,
    elf_path: pathlib.Path,
    map_path: pathlib.Path,
    entries: list[tuple[Function, str, str, str]],
) -> None:
    category_counts = collections.Counter(category for _, category, _, _ in entries)
    lines = [
        "# AirQFuzz relevant radio/protocol function pool",
        "#",
        "# Generic inclusion policy:",
        "#   Include compiled functions owned by the radio/transceiver layer, BLE",
        "#   controller/link layer, HCI, L2CAP, ATT/GATT, GAP, SMP, security state,",
        "#   and the controller/host task entry points that dispatch those protocols.",
        "#",
        "# Generic exclusion policy:",
        "#   Exclude application profiles and services, board/GPIO/ADC/flash startup,",
        "#   FSCI/vendor/test management, BR/EDR compatibility, debug/logging,",
        "#   generic OS/runtime/memory helpers, application-specific mesh control, and",
        "#   standalone crypto primitives. Protocol-owned crypto orchestration remains",
        "#   included through the SMP/controller components.",
        "#",
        "# This ownership-based policy is intended to be applied equivalently to other",
        "# frameworks: select functions from semantically corresponding protocol/radio",
        "# components, then intersect them with the functions linked into each firmware.",
        f"# ELF: {elf_path}",
        f"# ELF SHA-256: {file_sha256(elf_path)}",
        f"# Linker map: {map_path}",
        f"# Linker-map SHA-256: {file_sha256(map_path)}",
        f"# Total functions: {len(entries)}",
        "# Category counts:",
    ]
    for category in sorted(category_counts):
        lines.append(f"#   {category}: {category_counts[category]}")
    lines.extend(
        [
            "#",
            "# Columns: address\tsize\tcategory\tfunction\tcomponent\treason",
        ]
    )
    for function, category, owner, reason in entries:
        lines.append(
            f"0x{function.address:08x}\t0x{function.size:x}\t{category}\t"
            f"{function.name}\t{owner}\t{reason}"
        )
    output_path.write_text("\n".join(lines) + "\n")


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("--elf", type=pathlib.Path, default=pathlib.Path("target-nxp/nxp-ble.elf"))
    parser.add_argument(
        "--map",
        dest="map_path",
        type=pathlib.Path,
        default=pathlib.Path(
            "target-nxp/usbkw41z_kw41z_wireless_examples_bluetooth_heart_rate_sensor_bm/"
            "Debug/usbkw41z_kw41z_wireless_examples_bluetooth_heart_rate_sensor_bm.map"
        ),
    )
    parser.add_argument(
        "--output",
        type=pathlib.Path,
        default=pathlib.Path("target-nxp/relevant_function_pool.txt"),
    )
    arguments = parser.parse_args()

    elf_functions = read_elf_functions(arguments.elf)
    owners = read_map_owners(arguments.map_path, elf_functions)
    entries: list[tuple[Function, str, str, str]] = []
    for key, owner in owners.items():
        classification = classify_owner(owner)
        if classification is None:
            continue
        category, reason = classification
        function = elf_functions[key]
        if not include_function(function, category):
            continue
        entries.append((function, category, normalize_owner(owner), reason))

    entries.sort(key=lambda entry: (entry[0].address, entry[0].name))
    if not entries:
        raise SystemExit("no relevant functions were classified")
    write_pool(arguments.output, arguments.elf, arguments.map_path, entries)
    print(f"wrote {len(entries)} functions to {arguments.output}")


if __name__ == "__main__":
    main()
