
struct State {
  data_connection,
  advertising_data_hex,
  scan_response_data_hex,
  advertising_radio_active,
  advertising_exchange_phase,
  central_connect_req_hex,
  advertising_event_armed,
  connection_event_armed,
  pending_connection_rx_pdu_hex,
  pending_connection_rx_type,
  pending_connection_rx_ack,
  pending_connection_tx_payload_hex,
}

fn apply_patches() {
  // Patch policy: every entry below must correspond to hardware state that the
  // emulator cannot currently produce. These bring-up substitutions are not all
  // cycle-accurate peripheral models. In particular, entries marked TEMPORARY
  // must be removed once the equivalent oscillator, XCVR, clock, or BTLE model
  // can expose the same state through normal firmware MMIO accesses.

  // CLOCK_InitOsc0 programs MCG_C2 and then waits for MCG_S.OSCINIT0, a status
  // bit asserted by the external crystal oscillator. QEMU does not implement
  // the KW41Z oscillator, so the loop can never complete. Bypass only this
  // oscillator setup/wait function so startup can proceed to BLE initialization.
  common::patch_function("CLOCK_InitOsc0", arm::RETURN);

  // NV_ReadHWParameters reads factory production data and validates its CRC in
  // the final flash sector. That board-specific production area is not included
  // in nxp-ble.bin. The real SDK fills the complete hardwareParameters_t with
  // 0xFF and returns status 1 when production data is invalid. The production-
  // data hook reproduces that behavior so ControllerSetBD_ADDR executes its
  // normal UID/SHA-256/OUI derivation instead of accepting zero-filled BSS as a
  // valid public address. hook_board_production_data supplies that exact buffer
  // and return status at the patched function boundary.
  common::patch_function("NV_ReadHWParameters", arm::RETURN);

  // After deriving replacement parameters, ControllerSetBD_ADDR persists them
  // with NV_WriteHWParameters. The backing production flash sector is absent in
  // emulation and this function returns a status_t in r0. Return success directly
  // with `movs r0,#0; bx lr`; no output buffer or other side effect is required.
  // UID hashing, address construction, and controller setup remain firmware.
  common::patch_function("NV_WriteHWParameters", [0x00, 0x20, 0x70, 0x47]);

  // XCVR_Init normally loads RSIM.MISC and extracts RADIO_VERSION. Replace the
  // four-byte "ldr r3, [r3,#0x10]; lsrs r2,r3,#24" sequence with
  // "movs r2,#3; nop". ID 0x03 is accepted for KW41Z v1 hardware. This bypasses
  // only the unavailable RSIM identification register, not XCVR_Init itself.
  common::patch_address(0x0001D488, [0x03, 0x22, 0x00, 0xBF]);

  // XCVR_Configure waits for XCVR_STATUS.TSM_COUNT to equal END_OF_RX_WU after
  // starting the analog transceiver state machine. QEMU has no XCVR TSM, so the
  // condition never changes. NOP only the backwards conditional branch; all
  // configuration and calibration calls before and after the wait still run.
  common::patch_address(0x0001E022, arm::NOP);

  // rx_dc_est_average repeats the same TSM warm-up wait before sampling DCOC.
  // Remove only its backwards branch for the same missing-hardware reason.
  common::patch_address(0x0001E3C4, arm::NOP);

  // DCOC_DC_EST is an analog receiver measurement. Replace its MMIO load with
  // "movs r2,#0" so the real averaging/trim algorithm receives a stable neutral
  // sample instead of fuzzer-controlled noise from an unimplemented peripheral.
  common::patch_address(0x0001E3D2, [0x00, 0x22]);

  // CLOCK_SetFeeMode waits for MCG_C4 writeback and MCG_S.CLKST hardware state.
  // The MCG peripheral is absent, so both backwards branches are impossible to
  // satisfy. NOP only the two wait branches and retain the clock setup function.
  common::patch_address(0x00022C5A, arm::NOP);
  common::patch_address(0x00022C6A, arm::NOP);

  // AES_128_Encrypt delegates every block to the unimplemented KW41Z LTC
  // accelerator. This image has pairing and bonding compiled out, and the
  // canonical unencrypted data-channel replay reaches ATT MTU without consuming
  // the AES output. Return from this void hardware leaf instead of carrying a
  // software LTC replacement in the target hook. This intentionally does not
  // provide valid cryptography: restore a real AES block implementation before
  // testing pairing, encryption, privacy, signing, or other security behavior.
  common::patch_function("AES_128_Encrypt", arm::RETURN);

  // pfd_read_llh_register performs a volatile halfword read from the KW41Z BTLE
  // register bank at 0x4005_B000. The generic MMIO backend otherwise supplies a
  // new fuzz value for every read, so firmware cannot observe values it just
  // wrote while resetting and configuring the link layer. hook_ll_registers
  // maintains the hardware's basic read-after-write behavior and supplies zero
  // for untouched reset-state registers. Patch only the one-instruction read
  // leaf; all register-update, reset, advertising, and controller logic remains.
  common::patch_function("pfd_read_llh_register", arm::RETURN);

  // pfd_read_llh_fifo performs repeated volatile reads from the BTLE FIFO
  // window. Unlike ordinary RAM, each halfword read pops hardware state. QEMU's
  // generic MMIO backend cannot supply that state and stops before the previous
  // post-return hook can run. Replace only this hardware leaf with `bx lr`;
  // hook_link_layer copies bytes from the causally armed modeled FIFO into the
  // caller's original destination at function entry. All descriptor parsing,
  // packet allocation, LL control handling, and host delivery remain firmware.
  common::patch_function("pfd_read_llh_fifo", arm::RETURN);

  // ll_send_pdu reads XCVR_MISC.BLE_ARB_CTRL (0x4005_C288) directly before
  // loading a data-channel TX FIFO. The register's documented reset value is
  // 0x00000000, meaning BLE coexistence has not relinquished the radio. This
  // QEMU target has no XCVR_MISC peripheral, so the previously unseen direct
  // MMIO read stops execution even though 17 fuzzed MMIO values remain. Replace
  // only that load at 0x2BFC with `movs r0,#0`; all FIFO selection, LL_VERSION_IND
  // construction, descriptor programming, and packet-ready logic still execute.
  common::patch_address(0x00002BFC, [0x00, 0x20]);

  // RADIO-FUZZING SCOPE PATCH: application timers are not part of the selected
  // radio/LL/ATT milestone. Return a stable zero counter instead of maintaining
  // a TPM model. The independent BTLE connection clock still schedules every
  // modeled data-channel Radio_0 event causally.
  common::patch_function("StackTimer_GetCounterValue", [0x00, 0x20, 0x70, 0x47]);

  // TPM_StartTimer and TPM_StopTimer access absent TPM MMIO. They are hardware-
  // only leaves for application timers this target intentionally does not
  // expire, so bypass their polling without waking TMR_Task or callbacks.
  common::patch_function("TPM_StartTimer", arm::RETURN);
  common::patch_function("TPM_StopTimer", arm::RETURN);

  // Ignore application output-compare programming for the same scoped reason.
  // Connection anchors and radio packet delivery do not use this TPM path.
  common::patch_function("TPM_SetupOutputCompare", arm::RETURN);

  // BOARD_GetMCUUid depends on read-only SIM identity registers that are outside
  // this radio/LL/ATT fuzz target. Its callers initialize both the UID buffer
  // and length to zero. Returning without changing them makes controller setup
  // derive one deterministic fallback address from SHA-256(empty), while SMP
  // key derivation intentionally remains disabled because len == 0. This avoids
  // a synthetic board-identity model without bypassing controller setup.
  common::patch_function("BOARD_GetMCUUid", arm::RETURN);

  // BOARD_GetBatteryLevel depends entirely on ADC0 bandgap and VBAT/4 samples
  // from hardware that this QEMU target does not implement. Return a stable 92%
  // board reading instead of modeling three ADC/DCDC leaves in this BLE hook.
  // The value exactly matches the previous model: its 3.00 V samples produced
  // (300 - 180) * 100 / (310 - 180) = 92 using board.c's integer arithmetic.
  // This bypass affects only the environmental battery measurement; Battery
  // Service configuration and all BLE controller/host behavior remain firmware.
  common::patch_function("BOARD_GetBatteryLevel", [0x5c, 0x20, 0x70, 0x47]);

  // RADIO-FUZZING SCOPE PATCH: the reference heart-rate application normally
  // allocates three application timers and waits for PB1 before BleApp_Start.
  // Heart-rate, battery, and board-button behavior are outside this target's
  // radio/LL/ATT fuzzing scope. Replace only the third TMR_AllocateTimer call at
  // the end of BleApp_Config (0x0001d030) with `bl BleApp_Start`.
  //
  // Binary Ninja and source confirm that all GAP/GATT services and advertising
  // state are configured before this instruction. BleApp_Start then follows its
  // normal firmware path through BleApp_Advertise and GAP/HCI/controller setup.
  // No controller, radio, connection validator, packet constructor, or ISR branch
  // is forced. The original instruction was `bl TMR_AllocateTimer`; the Thumb-2
  // encoding below is `bl 0x0001cec4` from address 0x0001d030.
  common::patch_address(0x0001D030, [0xff, 0xf7, 0x48, 0xff]);

  // TMR_Task is compiled as an RTOS `while (1)` thread whose OSA_EventWait call
  // suspends its stack on hardware. The cooperative OSA implementation used in
  // this firmware image only marks the task blocked and returns, so the thread
  // otherwise loops forever and starves Host_Task. Fall through after one full
  // timer-service iteration; the OSA scheduler will call it again only when the
  // timer event marks the task runnable, matching the intended suspension point.
  common::patch_address(0x000200DA, arm::NOP);

}

fn log_tx_packet(packet_type) {
  // Green denotes a packet transmitted by the emulated KW41Z peripheral.
  // Keep the reset sequence in the same log record so following emulator
  // messages are not accidentally colorized by terminals that support ANSI.
  log::info!("\x1b[1;32mTX: =============={}==============\x1b[0m", packet_type);
}

fn log_rx_packet(packet_type) {
  // Cyan denotes a packet received by the emulated KW41Z peripheral from the
  // external Scapy central. Direction is always from the firmware's viewpoint.
  log::info!("\x1b[1;36mRX: =============={}==============\x1b[0m", packet_type);
}

pub fn main(api) {
    // Enable run-level AirQFuzz feedback only for this U-Fuzz hook. The
    // standalone hook_without_fuzzer.rs does not call this function, so normal
    // replay neither records paths nor emits UDP notifications. The reference
    // is generated from the unmutated input-217.bin execution.
    common::enable_ufuzz_feedback("target-nxp/unique_basic_block_vec_ref.txt");

    // This state contains only target orchestration that is not itself a BTLE
    // register or FIFO. Hardware-visible register, W1C, ACK, CONNECT_REQ-load,
    // and RX-stream state lives in peripherals::kw41z so it changes atomically
    // at modeled radio events rather than being hard-coded in this hook.
    let cfg = State {
      data_connection: false,
      advertising_data_hex: "",
      scan_response_data_hex: "",
      advertising_radio_active: false,
      advertising_exchange_phase: 0,
      central_connect_req_hex: "",
      advertising_event_armed: false,
      connection_event_armed: false,
      pending_connection_rx_pdu_hex: "",
      pending_connection_rx_type: "",
      pending_connection_rx_ack: false,
      pending_connection_tx_payload_hex: "",
    };

    // Apply Firmware Patches
    api.on_init(apply_patches);

    // This is the fuzzing hook, so complete BLE packets always use the reference
    // U-Fuzz ZMQ REQ/REP endpoint. Start the Docker-side REP server before using
    // this file. Select hook_without_fuzzer.rs for standalone replay.
    log::info!("U-Fuzz ZMQ packet mutation is enabled at tcp://127.0.0.1:5555");

    // Restore the BLE packet communication bridge. The KW41Z controller does
    // not use Zephyr's radio_pkt_tx_set/radio_pkt_rx_set functions; its actual
    // hardware boundary is pfd_write_llh_fifo/pfd_read_llh_fifo.
    hook_link_layer(api, cfg);
    hook_ll_registers(api, cfg);
    hook_board_production_data(api);
    hook_advertising_radio(api, cfg);

    //  ------------ Platform and application startup ------------
    // api.on_basic_block(Some(symbolizer::resolve("hardware_init")?), |_| log::info!("===========hardware_init==========="));
    // api.on_basic_block(Some(symbolizer::resolve("OSA_TaskCreate")?), |_| log::info!("===========OSA_TaskCreate==========="));
    // api.on_basic_block(Some(symbolizer::resolve("OSA_Start")?), |_| log::info!("===========OSA_Start==========="));
    // api.on_basic_block(Some(symbolizer::resolve("main_task")?), |_| log::info!("===========main_task==========="));
    // api.on_basic_block(Some(symbolizer::resolve("BleApp_Init")?), |_| log::info!("===========BleApp_Init==========="));

    //  ------------ BLE transceiver initialization ------------
    // api.on_basic_block(Some(symbolizer::resolve("XCVR_Init")?), |_| log::info!("===========XCVR_Init==========="));
    // api.on_basic_block(Some(symbolizer::resolve("XCVR_GetDefaultConfig")?), |_| log::info!("===========XCVR_GetDefaultConfig==========="));
    // api.on_basic_block(Some(symbolizer::resolve("handle_ifr")?), |_| log::info!("===========handle_ifr==========="));
    // api.on_basic_block(Some(symbolizer::resolve("XCVR_Configure")?), |_| log::info!("===========XCVR_Configure==========="));
    // api.on_basic_block(Some(symbolizer::resolve("XCVR_SetXtalTrim")?), |_| log::info!("===========XCVR_SetXtalTrim==========="));
    // api.on_basic_block(Some(symbolizer::resolve("XCVR_ChangeMode")?), |_| log::info!("===========XCVR_ChangeMode==========="));
    // api.on_basic_block(Some(symbolizer::resolve("XcvrPanic")?), |_| log::info!("===========XcvrPanic==========="));

    //  ------------ BLE controller and link-layer initialization ------------
    // api.on_basic_block(Some(symbolizer::resolve("Controller_TaskInit")?), |_| log::info!("===========Controller_TaskInit==========="));
    // api.on_basic_block(Some(symbolizer::resolve("Controller_Init")?), |_| log::info!("===========Controller_Init==========="));
    // api.on_basic_block(Some(symbolizer::resolve("ll_init")?), |_| log::info!("===========ll_init==========="));
    // api.on_basic_block(Some(symbolizer::resolve("ll_init_advertiser")?), |_| log::info!("===========ll_init_advertiser==========="));

    //  ------------ BLE host initialization ------------
    // api.on_basic_block(Some(symbolizer::resolve("Ble_HostTaskInit")?), |_| log::info!("===========Ble_HostTaskInit==========="));
    // api.on_basic_block(Some(symbolizer::resolve("Ble_HostInitialize")?), |_| log::info!("===========Ble_HostInitialize==========="));
    // api.on_basic_block(Some(symbolizer::resolve("InternalBle_Initialize")?), |_| log::info!("===========InternalBle_Initialize==========="));
    // api.on_basic_block(Some(symbolizer::resolve("Hci_Init")?), |_| log::info!("===========Hci_Init==========="));
    // api.on_basic_block(Some(symbolizer::resolve("L2ca_Init")?), |_| log::info!("===========L2ca_Init==========="));
    // api.on_basic_block(Some(symbolizer::resolve("Sm_Init")?), |_| log::info!("===========Sm_Init==========="));
    // api.on_basic_block(Some(symbolizer::resolve("Gatt_Init")?), |_| log::info!("===========Gatt_Init==========="));
    // api.on_basic_block(Some(symbolizer::resolve("GattDb_Init")?), |_| log::info!("===========GattDb_Init==========="));
    // api.on_basic_block(Some(symbolizer::resolve("DevDb_Init")?), |_| log::info!("===========DevDb_Init==========="));
    // api.on_basic_block(Some(symbolizer::resolve("Hci_Reset")?), |_| log::info!("===========Hci_Reset==========="));
    // api.on_basic_block(Some(symbolizer::resolve("App_GenericCallback")?), |_| log::info!("===========App_GenericCallback==========="));
    // api.on_basic_block(Some(symbolizer::resolve("App_Thread")?), |_| log::info!("===========App_Thread==========="));
    // api.on_basic_block(Some(symbolizer::resolve("BleApp_GenericCallback")?), |_| log::info!("===========BleApp_GenericCallback==========="));
    // api.on_basic_block(Some(symbolizer::resolve("BleApp_Config")?), |_| log::info!("===========BleApp_Config==========="));
    // api.on_basic_block(Some(symbolizer::resolve("BleApp_Start")?), |_| log::info!("===========BleApp_Start==========="));
    // api.on_basic_block(Some(symbolizer::resolve("BleApp_Advertise")?), |_| log::info!("===========BleApp_Advertise==========="));
    // api.on_basic_block(Some(symbolizer::resolve("App_StartAdvertising")?), |_| log::info!("===========App_StartAdvertising==========="));
    // api.on_basic_block(Some(symbolizer::resolve("BleApp_HandleKeys")?), |_| log::info!("===========BleApp_HandleKeys==========="));
    // api.on_basic_block(Some(symbolizer::resolve("Switch_Press_ISR")?), |_| log::info!("===========Switch_Press_ISR==========="));
    // api.on_basic_block(Some(symbolizer::resolve("Gap_SetAdvertisingParameters")?), |_| log::info!("===========Gap_SetAdvertisingParameters==========="));
    // api.on_basic_block(Some(symbolizer::resolve("Gap_SetAdvertisingData")?), |_| log::info!("===========Gap_SetAdvertisingData==========="));
    // api.on_basic_block(Some(symbolizer::resolve("Gap_StartAdvertising")?), |_| log::info!("===========Gap_StartAdvertising==========="));

    //  ------------ Controller task and radio interrupt path ------------
    // hook_ll_registers models the LL command/status/interrupt cycle and pends
    // Radio_0 only after firmware enables advertising and the modeled radio
    // reaches its scheduled completion. No fixed interrupt injection is used.
    // api.on_basic_block(Some(symbolizer::resolve("Controller_TaskHandler")?), |_| log::info!("===========Controller_TaskHandler==========="));
    // api.on_basic_block(Some(symbolizer::resolve("ll_task_handler")?), |_| log::info!("===========ll_task_handler==========="));
    // api.on_basic_block(Some(symbolizer::resolve("Hci_SendPacketToController")?), |_| log::info!("===========Hci_SendPacketToController==========="));
    // api.on_basic_block(Some(symbolizer::resolve("ll_handle_set_advertise_enable")?), |_| log::info!("===========ll_handle_set_advertise_enable==========="));
    // api.on_basic_block(Some(symbolizer::resolve("Controller_InterruptHandler")?), |_| log::info!("===========Controller_InterruptHandler==========="));
    // api.on_basic_block(Some(symbolizer::resolve("llh_isr_handler")?), |_| log::info!("===========llh_isr_handler==========="));
    // api.on_basic_block(Some(symbolizer::resolve("ll_decode_interrupt_type")?), |_| log::info!("===========ll_decode_interrupt_type==========="));
    // api.on_basic_block(Some(symbolizer::resolve("ll_handle_adv_intr")?), |_| log::info!("===========ll_handle_adv_intr==========="));
    // api.on_basic_block(Some(symbolizer::resolve("ll_handle_slave_conn_created_ind")?), |_| log::info!("===========ll_handle_slave_conn_created_ind==========="));
    // api.on_basic_block(Some(symbolizer::resolve("ll_retrieve_connectable_adv_connection")?), |_| log::info!("===========ll_retrieve_connectable_adv_connection==========="));
    // api.on_basic_block(Some(symbolizer::resolve("llh_get_conn_params")?), |_| log::info!("===========llh_get_conn_params==========="));
    // api.on_basic_block(Some(symbolizer::resolve("llh_set_llh_quick_tx_feature_config")?), |_| log::info!("===========llh_set_llh_quick_tx_feature_config==========="));
    // api.on_basic_block(Some(symbolizer::resolve("ll_conn_perform_anchor_point_move")?), |_| log::info!("===========ll_conn_perform_anchor_point_move==========="));
    // api.on_basic_block(Some(symbolizer::resolve("ll_conn_is_to_move_anchor_point")?), |_| log::info!("===========ll_conn_is_to_move_anchor_point==========="));
    // api.on_basic_block(Some(symbolizer::resolve("gap_triggerConnectionCallback")?), |_| log::info!("===========gap_triggerConnectionCallback==========="));
    // api.on_basic_block(Some(symbolizer::resolve("BleApp_ConnectionCallback")?), |_| log::info!("===========BleApp_ConnectionCallback==========="));
    // api.on_basic_block(Some(symbolizer::resolve("ll_handle_conn_interrupt")?), |_| log::info!("===========ll_handle_conn_interrupt==========="));

    // This is a functional protocol observation rather than milestone logging.
    // The Python peer sends FEATURE_REQ only after the real version handler runs.
    api.on_basic_block(Some(symbolizer::resolve("ll_handle_version_indication_pdu")?), |_| {
      // LL_VERSION_IND is the only current transition gated by completion of a
      // real firmware receive handler rather than a peripheral TX response. The
      // Python state machine decides whether processing this packet makes a new
      // central request ready; this symbol hook does not choose the next type.
      let next_pdu = common::kw41z_note_central_packet_processed("LL_VERSION_IND");
      queue_kw41z_central_packet(cfg, next_pdu, 16);
    });
    // api.on_basic_block(Some(symbolizer::resolve("hci_td_deliver_acl_data_to_host")?), |_| log::info!("===========hci_td_deliver_acl_data_to_host==========="));
    // api.on_basic_block(Some(symbolizer::resolve("L2ca_RecvDataCallback")?), |_| log::info!("===========L2ca_RecvDataCallback==========="));
    // api.on_basic_block(Some(symbolizer::resolve("att_l2caCbMsgHandler")?), |_| log::info!("===========att_l2caCbMsgHandler==========="));
    // api.on_basic_block(Some(symbolizer::resolve("AttServer_SendExchangeMtuResponse")?), |_| log::info!("===========AttServer_SendExchangeMtuResponse==========="));
    // api.on_basic_block(Some(symbolizer::resolve("Sm_L2caCbMsgHandler")?), |_| log::info!("===========Sm_L2caCbMsgHandler==========="));
    // api.on_basic_block(Some(symbolizer::resolve("SmStates_RunStateMachine")?), |_| log::info!("===========SmStates_RunStateMachine==========="));
    // api.on_basic_block(Some(symbolizer::resolve("L2ca_SendSmpData")?), |_| log::info!("===========L2ca_SendSmpData==========="));
    // api.on_basic_block(Some(symbolizer::resolve("SmStates_GeneratePairingFailedPacketAndEvent")?), |_| log::info!("===========SmStates_GeneratePairingFailedPacketAndEvent==========="));
  }

  fn hook_link_layer(api, cfg) {
    // Reset all packet-protocol state before every input. This is essential for
    // deterministic snapshots: one fuzz case must not inherit sequence numbers,
    // connection state, or a partially consumed FIFO packet from another case.
    api.on_prepare_run(|| {
      cfg.data_connection = false;
      common::reset_ble_state();
    });

    // pfd_write_llh_fifo is the final KW41Z software boundary before bytes are
    // written to the BTLE hardware FIFO. r2 points to the source bytes and r3 is
    // the exact byte count, so capture the packet before the function consumes it.
    api.on_basic_block(Some(symbolizer::resolve("pfd_write_llh_fifo")?), |_|
      handle_link_layer_packet(
        cfg,
        register::read("r2")?,
        register::read("r3")?,
        1,
        register::read("lr")?,
      ));

    // Connection TX payloads use pfd_write_llh_memory rather than the
    // advertising FIFO leaf. Observe the firmware-owned bytes at this final
    // software boundary; descriptor construction and TX-ready signaling still
    // execute normally after the hook returns.
    api.on_basic_block(Some(symbolizer::resolve("pfd_write_llh_memory")?), |_|
      handle_link_layer_packet(
        cfg,
        register::read("r2")?,
        register::read("r3")?,
        1,
        register::read("lr")?,
      ));

    // Payload bytes reach BTLE memory before the controller writes their data
    // descriptor. Reconstruct the standards-facing PDU only here, where r3 is
    // the real LLID selected by ll_send_pdu or ll_load_packet_to_fifo. This is
    // required for ACL/ATT traffic because it uses LLID 2 rather than LLID 3.
    api.on_basic_block(Some(symbolizer::resolve("llh_update_data_descriptor")?), |_|
      handle_connection_tx_descriptor(
        cfg,
        register::read("r2")?,
        register::read("r3")?,
      ));

    // pfd_read_llh_fifo is the hardware pop leaf. apply_patches replaces its
    // direct MMIO loop with a return, so copy the currently armed FIFO chunk into
    // the exact firmware destination at entry. Calls without an RX-ready event
    // receive zero and cannot advance the central-side conversation state.
    api.on_basic_block(Some(symbolizer::resolve("pfd_read_llh_fifo")?), |_| {
      handle_link_layer_packet(
        cfg,
        register::read("r2")?,
        register::read("r3")?,
        0,
        register::read("r0")?,
      );
    });
  }

  fn hook_ll_registers(api, cfg) {
    // Reset the BTLE peripheral for every input. The hook retains only protocol
    // scheduling fields; all firmware-visible registers and FIFO consumption
    // state are owned by peripherals::kw41z.
    api.on_prepare_run(|| {
      common::kw41z_reset_btle_state();
      cfg.advertising_data_hex = "";
      cfg.scan_response_data_hex = "";
      cfg.advertising_radio_active = false;
      cfg.advertising_exchange_phase = 0;
      cfg.central_connect_req_hex = "";
      cfg.advertising_event_armed = false;
      cfg.connection_event_armed = false;
      cfg.pending_connection_rx_pdu_hex = "";
      cfg.pending_connection_rx_type = "";
      cfg.pending_connection_rx_ack = false;
      cfg.pending_connection_tx_payload_hex = "";
      common::reset_kw41z_advertising_event_clock();
      common::reset_kw41z_connection_event_clock();
    });

    api.on_interrupt(None, Some(0x28), |_, _| {
      if !common::take_kw41z_connection_event_interrupt() {
        return;
      }

      // The independent KW41Z BTLE clock owns when Radio_0 is raised. Populate
      // the hardware-visible FIFO and status only at that interrupt boundary,
      // so firmware cannot observe an RX packet before its connection anchor.
      cfg.connection_event_armed = false;
      if (common::kw41z_read_btle_register(0x08) & 8) == 0 {
        log::warn!("KW41Z BTLE connection event expired while interrupt type 8 was disabled");
        return;
      }

      if cfg.pending_connection_rx_pdu_hex == "" {
        log::warn!("KW41Z BTLE deadline had no central packet queued by the BLE peer");
        return;
      }

      // The BLE peer in ble_stack_update.py owns packet order and response
      // matching. This hook only materializes its already-selected PDU using the
      // verified KW41Z RX FIFO/status representation at the radio deadline. The
      // peripheral installs FIFO bytes, RX count, interrupt, established, and
      // ACK status as one transaction so firmware cannot observe mixed events.
      let connection_rx_type = cfg.pending_connection_rx_type;
      let acknowledge_peripheral = cfg.pending_connection_rx_ack;
      let first_anchor = !cfg.data_connection;
      let connection_rx_fifo_hex = common::kw41z_materialize_connection_rx(
        cfg.pending_connection_rx_pdu_hex,
        first_anchor,
        acknowledge_peripheral,
      );
      cfg.pending_connection_rx_pdu_hex = "";
      cfg.pending_connection_rx_type = "";
      cfg.pending_connection_rx_ack = false;
      cfg.data_connection = true;

      log::info!("<============> KW41Z CONNECTION EVENT <============>");
      if first_anchor {
        log::info!("Connection 0 reached its first data-channel anchor with RX ready");
      }
      log_rx_packet(connection_rx_type);
      log::info!("Pkt. Type: {} selected by ble_stack_update.py", connection_rx_type);
      log::info!("KW41Z RX FIFO Bytes: {}", connection_rx_fifo_hex);
    });

    // Preserve every firmware write before the original pfd_write_llh_register
    // performs its MMIO store. Only the low halfword exists in hardware.
    api.on_basic_block(Some(symbolizer::resolve("pfd_write_llh_register")?), |_| {
      let offset = register::read("r0")?;
      let value = register::read("r1")? & 0xffff;
      if offset < 0x800 {
        common::kw41z_write_btle_register(offset, value);
        if offset == 0x10 && (value & 0x0002) != 0 {
          // ll_clear_interrupt(1, result) acknowledges advertising by writing
          // the detailed result read from 0x10, not by writing global status
          // 0x04. Arm the next advertising interval only after that real
          // firmware acknowledgement, matching the controller's event cycle.
          if cfg.advertising_radio_active && !cfg.advertising_event_armed {
            cfg.advertising_event_armed = true;
            common::arm_kw41z_advertising_event(2048);
          }
        }
        // LL command 0x40 enables advertising; 0x41 disables it. The controller
        // has already validated the HCI command and configured all advertising
        // registers before issuing this hardware command.
        if offset == 0x00 && value == 0x40 {
          cfg.advertising_radio_active = true;
          cfg.advertising_event_armed = true;
          common::arm_kw41z_advertising_event(64);
          // ll_get_adv_status reads the high byte of offset 0x10.
          common::kw41z_set_btle_register_bits(0x10, 0x0100);
        }
        else if offset == 0x00 && value == 0x41 {
          cfg.advertising_radio_active = false;
          cfg.advertising_event_armed = false;
          common::cancel_kw41z_advertising_event();
          common::kw41z_clear_btle_register_bits(0x10, 0xffff);
        }
      }
      else {
        log::warn!("BTLE register write outside shadow: offset=0x{:x}", offset);
      }
    });

    // Return the stored halfword in r0. apply_patches changes the hardware read
    // leaf to `bx lr`, so the caller receives this value through normal AAPCS
    // return semantics without consuming a fuzz input or changing its branches.
    api.on_basic_block(Some(symbolizer::resolve("pfd_read_llh_register")?), |_| {
      let offset = register::read("r0")?;
      if offset >= 0x800 {
        log::warn!("BTLE register read outside shadow: offset=0x{:x}", offset);
      }
      let value = common::kw41z_read_btle_register(offset);
      register::write("r0", value)?;
    });
  }

  fn hook_board_production_data(api) {
    api.on_basic_block(Some(symbolizer::resolve("NV_ReadHWParameters")?), |_| {
      let parameters = register::read("r0")?;
      // hardwareParameters_t is a packed 0x4a-byte structure in this firmware,
      // confirmed by both Flash_Adapter.h and the ELF symbol size.
      for offset in 0..0x4a {
        memory::write_u8(parameters + offset, 0xff);
      }
      register::write("r0", 1)?;
    });

  }

  fn hook_advertising_radio(api, cfg) {
    // Advertising command 0x40 arms an independent BTLE deadline in
    // peripherals::kw41z. The emulator wakes a sleeping Cortex-M and delivers
    // Radio_0 only after that deadline. Materialize the advertising result at
    // the interrupt boundary, without relying on the application StackTimer TPM.
    api.on_interrupt(None, Some(0x28), |_, _| {
      if !common::take_kw41z_advertising_event_interrupt() {
        return;
      }
      cfg.advertising_event_armed = false;
      if !cfg.advertising_radio_active {
        return;
      }
      if (common::kw41z_read_btle_register(0x08) & 1) == 0 {
        log::warn!("KW41Z advertising event expired while interrupt type 1 was disabled");
        return;
      }

      // Reconstruct the on-air PDU from firmware-owned advertising data,
      // address registers, and address-type configuration. Scapy supplies only
      // the external central response; firmware advertising policy remains real.
      let advertiser_address = common::kw41z_device_address_hex();
      let tx_add = (common::kw41z_read_btle_register(0x0c) >> 8) & 1;
      let adv_ind = common::build_kw41z_adv_ind(
        cfg.advertising_data_hex,
        advertiser_address,
        tx_add,
      );

      common::kw41z_set_btle_register_bits(0x04, 1);
      log::info!("<============> KW41Z RADIO TX EVENT <============>");

      if cfg.advertising_exchange_phase == 0 {
              // The first connectable advertising event receives a SCAN_REQ.
              // KW41Z hardware handles that request and transmits the configured
              // scan response without exposing the request as an ACL RX packet.
              common::zmq_transmit_receive(adv_ind, "00", 0);
              common::update_tx_data(adv_ind);
              let scan_req = common::zmq_transmit_receive(
                common::get_adv_rpl_data(),
                "01",
                0,
              );
              log_tx_packet("ADV_IND");
              log::info!("Pkt. Type: ADV_IND reconstructed from KW41Z LL state");
              log::info!("Pkt. Bytes: {}", adv_ind);
              log_rx_packet("SCAN_REQ");
              log::info!("Pkt. Type: SCAN_REQ generated by external Scapy central");
              log::info!("Pkt. Bytes: {}", scan_req);

              if cfg.scan_response_data_hex != "" {
                let scan_rsp = common::build_kw41z_scan_rsp(
                  cfg.scan_response_data_hex,
                  advertiser_address,
                  tx_add,
                );
                common::zmq_transmit_receive(scan_rsp, "00", 0);
                common::update_tx_data(scan_rsp);
                cfg.central_connect_req_hex = common::zmq_transmit_receive(
                  common::get_adv_rpl_data(),
                  "01",
                  0,
                );
                log_tx_packet("SCAN_RSP");
                log::info!("Pkt. Type: SCAN_RSP reconstructed from KW41Z LL state");
                log::info!("Pkt. Bytes: {}", scan_rsp);
                log::info!("Pkt. Type: CONNECT_REQ prepared for next advertising event");
                log::info!("Pkt. Bytes: {}", cfg.central_connect_req_hex);
              }
              else {
                // This heart-rate image does not configure scan-response data.
                // BLE permits a central to send CONNECT_REQ directly after a
                // connectable ADV_IND, so prepare that standards-valid response
                // rather than inventing a scan response the firmware never set.
                common::update_tx_data(adv_ind);
                cfg.central_connect_req_hex = common::zmq_transmit_receive(
                  common::get_connect_req_data(),
                  "01",
                  0,
                );
                log::info!("Pkt. Type: CONNECT_REQ prepared directly from ADV_IND");
                log::info!("Pkt. Bytes: {}", cfg.central_connect_req_hex);
              }

              cfg.advertising_exchange_phase = 1;
              // Advertising-result bit 1 reports a completed advertising event.
              common::kw41z_set_btle_register_bits(0x10, 0x0102);
      }
      else if cfg.advertising_exchange_phase == 1 && cfg.central_connect_req_hex != "" {
              // A real accepted CONNECT_REQ causes BTLE hardware to copy the
              // initiator address and connection parameters into the selected
              // connection-register window before asserting advertising-result
              // bit 6. Bit 7 is directed-advertising timeout. The unmodified
              // ll_handle_slave_conn_created_ind path then
              // validates and programs the connection or rejects it normally.
              if common::kw41z_load_connect_request(cfg.central_connect_req_hex) {
                common::zmq_transmit_receive(adv_ind, "00", 0);
                log_tx_packet("ADV_IND");
                log::info!("Pkt. Type: ADV_IND reconstructed from KW41Z LL state");
                log::info!("Pkt. Bytes: {}", adv_ind);
                log_rx_packet("CONNECT_REQ");
                log::info!("Pkt. Type: CONNECT_REQ received by modeled BTLE hardware");
                log::info!("Pkt. Bytes: {}", cfg.central_connect_req_hex);
                cfg.advertising_exchange_phase = 2;
                common::kw41z_set_btle_register_bits(0x10, 0x0040);
                // The CONNECT_REQ has been accepted by radio hardware. Schedule
                // the first connection anchor from win_offset=1 (one 1.25 ms
                // unit). The peripheral clock continues while firmware sleeps;
                // the Radio_0 interrupt hook materializes status only at expiry.
                // Start the shared central-side data-channel state machine only
                // after BTLE hardware has accepted and loaded CONNECT_REQ. It
                // selects the first Empty PDU; this hook only queues the result
                // for the CONNECT_REQ-derived first anchor.
                let first_pdu = common::kw41z_start_data_channel();
                queue_kw41z_central_packet(cfg, first_pdu, 0);
                cfg.connection_event_armed = true;
                common::arm_kw41z_connection_event(1);
              }
              else {
                log::warn!("Scapy central produced an invalid CONNECT_REQ; completing advertising without a connection");
                common::kw41z_set_btle_register_bits(0x10, 0x0102);
              }
      }
      else {
        common::zmq_transmit_receive(adv_ind, "00", 0);
        log_tx_packet("ADV_IND");
        log::info!("Pkt. Type: ADV_IND reconstructed from KW41Z LL state");
        log::info!("Pkt. Bytes: {}", adv_ind);
        common::kw41z_set_btle_register_bits(0x10, 0x0102);
      }

      // Radio_0 is already being delivered by the peripheral deadline.
    });
  }

  fn handle_link_layer_packet(cfg, pkt_buf_addr, pkt_length, direction, caller) {
    if pkt_length == 0 {
      return;
    }

    if direction == 1 {
      let pkt_data = memory_read_buffer(pkt_buf_addr, pkt_length);
      let pkt_hex = common::encode_hex(pkt_data);
      let caller_address = caller & 0xfffffffe;

      log::info!("<============> KW41Z TX FIFO <============>");
      if caller_address == 0x00008FCE {
        log::info!("Pkt. Type: Advertising Data (length-prefixed LL buffer load; not yet an on-air ADV PDU)");
        if pkt_length > 1 {
          cfg.advertising_data_hex = pkt_hex;
        }
      }
      else if caller_address == 0x00008FEA {
        log::info!("Pkt. Type: Scan Response Data (length-prefixed LL buffer load; not yet an on-air SCAN_RSP PDU)");
        if pkt_length > 1 {
          cfg.scan_response_data_hex = pkt_hex;
        }
      }
      else {
        log::info!("Pkt. Type: Other Link-Layer FIFO write (caller LR=0x{:08x})", caller_address);
      }
      log::info!("Pkt. Addr: 0x{:08x}", pkt_buf_addr);
      log::info!("Pkt. Length: {}", pkt_length);
      log::info!("Pkt. Bytes: {}", pkt_hex);

      if cfg.data_connection && caller_address == 0x0000940A && pkt_length > 0 {
        // Retain the firmware-owned bytes until llh_update_data_descriptor
        // supplies the matching LLID. Do not infer control-vs-ACL framing from
        // payload contents or from this leaf's fixed return address.
        cfg.pending_connection_tx_payload_hex = pkt_hex;
      }

      return;
    }

    // The peripheral owns whether offset 0x400 currently contains an RX event,
    // the stream cursor across the controller's small reads, and the occupancy
    // clear after descriptor/payload/trailer consumption. Reads outside an
    // active event return hardware-idle zero bytes without advancing BLE state.
    let pkt_data_hex = common::kw41z_read_connection_rx_fifo(caller, pkt_length);
    let pkt_data = common::decode_hex(pkt_data_hex)?;
    for idx in 0..pkt_length {
      memory::write_u8(pkt_buf_addr + idx, pkt_data[idx]);
    }

    log::info!("<============> KW41Z RX FIFO <============>");
    log::info!("Pkt. Addr: 0x{:08x}", pkt_buf_addr);
    log::info!("FIFO chunk length: {}", pkt_length);
    log::info!("FIFO chunk bytes: {}", pkt_data_hex);
  }

  fn handle_connection_tx_descriptor(cfg, pkt_length, llid) {
    if cfg.pending_connection_tx_payload_hex == "" {
      return;
    }

    let payload = common::decode_hex(cfg.pending_connection_tx_payload_hex)?;
    if pkt_length != payload.len() {
      log::warn!("KW41Z TX descriptor length {} does not match captured payload length {}", pkt_length, payload.len());
      cfg.pending_connection_tx_payload_hex = "";
      return;
    }

    let peripheral_tx_pdu = common::build_kw41z_data_pdu_from_payload(
      cfg.pending_connection_tx_payload_hex,
      llid,
    );
    cfg.pending_connection_tx_payload_hex = "";
    let pdu_type = common::classify_kw41z_data_pdu(peripheral_tx_pdu);
    common::zmq_transmit_receive(peripheral_tx_pdu, "00", 1);
    common::update_tx_data(peripheral_tx_pdu);
    log_tx_packet(pdu_type);
    log::info!("Pkt. Type: {} reconstructed from KW41Z TX descriptor LLID {}", pdu_type, llid);
    log::info!("Data-channel PDU: {}", peripheral_tx_pdu);

    // Pass every real peripheral TX PDU to the shared Python peer. Unexpected
    // packets produce no reply and leave its current protocol phase unchanged.
    let next_pdu = common::kw41z_observe_peripheral_pdu(peripheral_tx_pdu);
    queue_kw41z_central_packet(cfg, next_pdu, 16);
  }

  fn queue_kw41z_central_packet(cfg, pdu_hex, interval_units) {
    if pdu_hex == "" {
      return;
    }

    cfg.pending_connection_rx_type = common::kw41z_pending_packet_type();
    cfg.pending_connection_rx_ack = common::kw41z_pending_acknowledges_peripheral();
    let fuzzed_pdu_hex = common::zmq_transmit_receive(pdu_hex, "01", 1);
    if fuzzed_pdu_hex != pdu_hex {
      log::info!("U-Fuzz RX mutation: {} -> {}", pdu_hex, fuzzed_pdu_hex);
    }
    cfg.pending_connection_rx_pdu_hex = fuzzed_pdu_hex;

    // interval_units zero is used while CONNECT_REQ is still scheduling its
    // first anchor. Later response-gated packets arm their own 20 ms event.
    if interval_units > 0 && !cfg.connection_event_armed {
      cfg.connection_event_armed = true;
      common::arm_kw41z_connection_event(interval_units);
    }
  }

  fn memory_read_buffer(addr, length) {
    let pkt_data = [];
    for idx in 0..length {
      pkt_data.push(memory::read_u8(addr + idx)?);
    }
    return pkt_data;
  }
