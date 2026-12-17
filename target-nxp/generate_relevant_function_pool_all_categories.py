#!/usr/bin/env python3

import argparse
import collections
import importlib.util
import pathlib


GENERATOR_PATH = pathlib.Path(__file__).with_name("generate_relevant_function_pool.py")


def load_core_generator():
    specification = importlib.util.spec_from_file_location("nxp_core_pool", GENERATOR_PATH)
    if specification is None or specification.loader is None:
        raise SystemExit(f"cannot load {GENERATOR_PATH}")
    module = importlib.util.module_from_spec(specification)
    specification.loader.exec_module(module)
    return module


RUNTIME_OWNER_CLASSIFICATIONS = {
    "lib_ble_kw41z_controller.a(bt_fw_os_al.o)": (
        "CONTROLLER_OS_ADAPTER",
        "controller packet-buffer and timer services",
    ),
    "lib_ble_kw41z_controller.a(platform_abs.o)": (
        "CONTROLLER_PLATFORM_ADAPTER",
        "controller access to platform services",
    ),
    "lib_ble_kw41z_controller.a(platform_power_save.o)": (
        "CONTROLLER_POWER_RUNTIME",
        "controller runtime power-state transitions around radio activity",
    ),
    "framework/TimersManager/Source/TMR_Adapter.o": (
        "BLE_TIMER_ADAPTER",
        "hardware-facing stack timer used to schedule controller events",
    ),
    "framework/TimersManager/Source/TimersManager.o": (
        "BLE_TIMER_MANAGER",
        "software timers that dispatch BLE stack and application events",
    ),
    "framework/OSAbstraction/Source/fsl_os_abstraction_bm.o": (
        "TASK_IRQ_RUNTIME",
        "task, event, and interrupt dispatch required by the BLE stack",
    ),
    "framework/MemManager/Source/MemManager.o": (
        "PACKET_MEMORY_RUNTIME",
        "buffer allocation used by BLE messages and packets",
    ),
    "framework/Messaging/Source/Messaging.o": (
        "MESSAGE_QUEUE_RUNTIME",
        "message queues used between BLE tasks",
    ),
    "framework/Lists/GenericList.o": (
        "MESSAGE_QUEUE_RUNTIME",
        "list primitives used by BLE queues and protocol state",
    ),
    "framework/FunctionLib/FunctionLib.o": (
        "PROTOCOL_DATA_RUNTIME",
        "byte-copy and comparison primitives used by packet processing",
    ),
    "framework/LowPower/Source/MKW41Z/PWR.o": (
        "CONTROLLER_POWER_RUNTIME",
        "power-mode state consulted while scheduling radio activity",
    ),
    "framework/MWSCoexistence/Source/MWS.o": (
        "RADIO_COEXISTENCE_RUNTIME",
        "radio coexistence arbitration on the controller execution path",
    ),
    "framework/SecLib/SecLib.o": (
        "SMP_CRYPTO_SUPPORT",
        "security primitives called by pairing and key management",
    ),
    "framework/RNG/Source/RNG.o": (
        "SMP_CRYPTO_SUPPORT",
        "random-number service used by BLE security procedures",
    ),
    "drivers/fsl_ltc.o": (
        "SMP_CRYPTO_SUPPORT",
        "LTC hardware interface used by BLE security procedures",
    ),
    "drivers/fsl_trng.o": (
        "SMP_CRYPTO_SUPPORT",
        "TRNG hardware interface used by BLE security procedures",
    ),
    "lib_crypto_m0.a(SW_RNG.o)": (
        "SMP_CRYPTO_SUPPORT",
        "software random-number implementation used by pairing",
    ),
    "lib_crypto_m0.a(SW_SHA256.o)": (
        "SMP_CRYPTO_SUPPORT",
        "SHA-256 implementation used by secure pairing",
    ),
    "lib_crypto_m0.a(big_integer.o)": (
        "SMP_CRYPTO_SUPPORT",
        "large-integer operations used by secure pairing",
    ),
    "lib_crypto_m0.a(ec_p_256.o)": (
        "SMP_CRYPTO_SUPPORT",
        "P-256 operations used by LE Secure Connections",
    ),
    "lib_crypto_m0.a(ecdh.o)": (
        "SMP_CRYPTO_SUPPORT",
        "ECDH key agreement used by LE Secure Connections",
    ),
    "framework/Flash/Internal/Flash_Adapter.o": (
        "SECURITY_STORAGE_RUNTIME",
        "persistent peer and bonding state used by GAP and SMP",
    ),
    "drivers/fsl_flash.o": (
        "SECURITY_STORAGE_RUNTIME",
        "flash operations backing persistent BLE security state",
    ),
    "drivers/fsl_tpm.o": (
        "TIMER_PERIPHERAL_RUNTIME",
        "TPM operations supporting firmware timer scheduling",
    ),
    "source/common/ble_conn_manager.o": (
        "BLE_APPLICATION_ORCHESTRATION",
        "connection callbacks that bridge the application and BLE stack",
    ),
    "source/common/gatt_db/gatt_database.o": (
        "BLE_APPLICATION_ORCHESTRATION",
        "GATT database initialization and handle lookup",
    ),
}


BOOT_OWNER_CLASSIFICATIONS = {
    "CMSIS/system_MKW41Z4.o": (
        "CPU_STARTUP",
        "CPU and SoC initialization before firmware task execution",
    ),
    "board/clock_config.o": (
        "BOARD_CLOCK_INIT",
        "board clock and RF oscillator initialization required by the radio",
    ),
    "drivers/fsl_clock.o": (
        "CLOCK_DRIVER_INIT",
        "clock-tree configuration required before controller and timers run",
    ),
    "drivers/fsl_pmc.o": (
        "POWER_CLOCK_INIT",
        "power and bandgap configuration required during board startup",
    ),
    "lib_ble_kw41z_controller.a(platform_board_init.o)": (
        "CONTROLLER_PLATFORM_INIT",
        "controller platform initialization before Link Layer execution",
    ),
}


RUNTIME_FUNCTION_CLASSIFICATIONS = {
    "main_task": (
        "BLE_APPLICATION_ORCHESTRATION",
        "main application task that initializes and dispatches BLE operation",
    ),
    "App_StartAdvertising": (
        "BLE_APPLICATION_ORCHESTRATION",
        "application-to-GAP transition that starts advertising",
    ),
    "App_RegisterGattServerCallback": (
        "BLE_APPLICATION_ORCHESTRATION",
        "registers the GATT callback used during connected operation",
    ),
    "App_NvmErase": (
        "SECURITY_STORAGE_RUNTIME",
        "application wrapper for erasing persistent BLE peer state",
    ),
    "App_NvmWrite": (
        "SECURITY_STORAGE_RUNTIME",
        "application wrapper for writing persistent BLE peer state",
    ),
    "App_NvmRead": (
        "SECURITY_STORAGE_RUNTIME",
        "application wrapper for reading persistent BLE peer state",
    ),
    "BleApp_Init": (
        "BLE_APPLICATION_ORCHESTRATION",
        "application BLE configuration performed before advertising",
    ),
    "BleApp_Start": (
        "BLE_APPLICATION_ORCHESTRATION",
        "application policy entry that begins BLE advertising",
    ),
    "BleApp_HandleKeys": (
        "BLE_APPLICATION_ORCHESTRATION",
        "unmodified firmware path that translates board input into BLE startup",
    ),
    "BleApp_GenericCallback": (
        "BLE_APPLICATION_ORCHESTRATION",
        "handles generic GAP events that advance BLE operation",
    ),
    "BOARD_GetTpmClock": (
        "TIMER_PERIPHERAL_RUNTIME",
        "provides the timer clock used by firmware scheduling",
    ),
    "InstallIRQHandler": (
        "IRQ_DISPATCH_RUNTIME",
        "installs runtime interrupt handlers used by controller peripherals",
    ),
}


BOOT_FUNCTION_CLASSIFICATIONS = {
    "Reset_Handler": (
        "CPU_STARTUP",
        "firmware reset entry that initializes memory and calls main",
    ),
    "hardware_init": (
        "BOARD_PLATFORM_INIT",
        "top-level board initialization required before BLE startup",
    ),
    "BOARD_DCDCInit": (
        "POWER_CLOCK_INIT",
        "board power initialization performed during startup",
    ),
}


def classify_additional(function, owner):
    normalized_owner = core.normalize_owner(owner)
    runtime = RUNTIME_FUNCTION_CLASSIFICATIONS.get(function.name)
    if runtime is not None:
        return "CAUSAL_RUNTIME_SUPPORT", runtime[0], normalized_owner, runtime[1]
    boot = BOOT_FUNCTION_CLASSIFICATIONS.get(function.name)
    if boot is not None:
        return "BOOT_PLATFORM_PREREQUISITE", boot[0], normalized_owner, boot[1]
    runtime = RUNTIME_OWNER_CLASSIFICATIONS.get(normalized_owner)
    if runtime is not None:
        return "CAUSAL_RUNTIME_SUPPORT", runtime[0], normalized_owner, runtime[1]
    boot = BOOT_OWNER_CLASSIFICATIONS.get(normalized_owner)
    if boot is not None:
        return "BOOT_PLATFORM_PREREQUISITE", boot[0], normalized_owner, boot[1]
    return None


def write_pool(output_path, elf_path, map_path, entries):
    scope_counts = collections.Counter(scope for _, scope, _, _, _ in entries)
    category_counts = collections.Counter(category for _, _, category, _, _ in entries)
    lines = [
        "# AirQFuzz comprehensive relevant-function pool",
        "#",
        "# This is a union coverage denominator. It intentionally contains three",
        "# labeled scopes in one file, so one overall coverage graph can be reported",
        "# while stacked or filtered results explain where that coverage occurred.",
        "#",
        "# Scopes:",
        "#   CORE_RADIO_PROTOCOL: input-facing radio and BLE protocol attack surface.",
        "#   CAUSAL_RUNTIME_SUPPORT: IRQ, timer, task, queue, memory, security, and",
        "#     application orchestration that causally delivers BLE events.",
        "#   BOOT_PLATFORM_PREREQUISITE: CPU, board, clock, power, and controller",
        "#     platform initialization needed before the BLE target becomes reachable.",
        "#",
        "# Deliberately excluded even from this comprehensive pool:",
        "#   heart-rate/battery profile behavior, LED/button/debounce paths, debug",
        "#   console code, generic C/libgcc helpers, unused peripheral drivers, weak",
        "#   default IRQ aliases, BR/EDR, DTM/test, and vendor-only management paths.",
        "# These functions may exist in the firmware, but are neither part of the BLE",
        "# attack surface nor causal prerequisites for reaching it in this target.",
        f"# ELF: {elf_path}",
        f"# ELF SHA-256: {core.file_sha256(elf_path)}",
        f"# Linker map: {map_path}",
        f"# Linker-map SHA-256: {core.file_sha256(map_path)}",
        f"# Total functions: {len(entries)}",
        "# Scope counts:",
    ]
    for scope in sorted(scope_counts):
        lines.append(f"#   {scope}: {scope_counts[scope]}")
    lines.append("# Category counts:")
    for category in sorted(category_counts):
        lines.append(f"#   {category}: {category_counts[category]}")
    lines.extend(
        [
            "#",
            "# Columns: address\tsize\tscope\tcategory\tfunction\tcomponent\treason",
        ]
    )
    for function, scope, category, owner, reason in entries:
        lines.append(
            f"0x{function.address:08x}\t0x{function.size:x}\t{scope}\t{category}\t"
            f"{function.name}\t{owner}\t{reason}"
        )
    output_path.write_text("\n".join(lines) + "\n")


def main():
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
        default=pathlib.Path("target-nxp/relevant_function_pool_all_categories.txt"),
    )
    arguments = parser.parse_args()

    elf_functions = core.read_elf_functions(arguments.elf)
    owners = core.read_map_owners(arguments.map_path, elf_functions)
    entries = []
    for key, owner in owners.items():
        function = elf_functions[key]
        core_classification = core.classify_owner(owner)
        if core_classification is not None:
            category, reason = core_classification
            if core.include_function(function, category):
                entries.append(
                    (
                        function,
                        "CORE_RADIO_PROTOCOL",
                        category,
                        core.normalize_owner(owner),
                        reason,
                    )
                )
                continue
        additional_classification = classify_additional(function, owner)
        if additional_classification is not None:
            scope, category, normalized_owner, reason = additional_classification
            entries.append((function, scope, category, normalized_owner, reason))

    entries.sort(key=lambda entry: (entry[0].address, entry[0].name))
    if not entries:
        raise SystemExit("no relevant functions were classified")
    write_pool(arguments.output, arguments.elf, arguments.map_path, entries)
    print(f"wrote {len(entries)} functions to {arguments.output}")


core = load_core_generator()


if __name__ == "__main__":
    main()
