fn apply_patches() {
    common::patch_function("CLOCK_CONFIG_FllStableDelay", arm::RETURN);
    common::patch_function("CLOCK_InitOsc0", arm::RETURN);
    common::patch_function("NV_ReadHWParameters", arm::RETURN);
}

pub fn main(api) {
    api.on_init(apply_patches);

    trace_function(api, "hardware_init");
    trace_function(api, "main_task");
    trace_function(api, "BleApp_Init");
    trace_function(api, "Ble_Initialize");
    trace_function(api, "Ble_HostInitialize");
    trace_function(api, "Ble_HostTaskInit");
    trace_function(api, "Controller_Init");
    trace_function(api, "Controller_TaskInit");
    trace_function(api, "Controller_TaskHandler");
    trace_function(api, "Controller_InterruptHandler");
    trace_function(api, "ll_init");
    trace_function(api, "ll_init_advertiser");
    trace_function(api, "ll_task_handler");
    trace_function(api, "ll_decode_interrupt_type");
    trace_function(api, "ll_handle_adv_intr");
    trace_function(api, "ll_handle_rx_ind");
    trace_function(api, "ll_packet_rx_callback");
    trace_function(api, "ll_process_rx_packet");
    trace_function(api, "llh_isr_handler");
    trace_function(api, "hci_td_handle_received_packet");
    trace_function(api, "hci_td_handle_send_single_adv");
    trace_function(api, "XCVR_Init");
    trace_function(api, "XCVR_GetDefaultConfig");
    trace_function(api, "handle_ifr");
    trace_function(api, "XCVR_Configure");
    trace_function(api, "XCVR_ChangeMode");
    trace_function(api, "XcvrPanic");

    api.on_mmio_read(None, None, trace_mmio_read);
    api.on_mmio_write(None, None, trace_mmio_write);
}

fn trace_function(api, name) {
    api.on_basic_block(Some(symbolizer::resolve(name)?), |pc| {
        log::info!("FUNCTION 0x{:08x}: {}", pc, symbolizer::lookup(pc)?);
    });
}

fn trace_mmio_read(pc, address, size, value) {
    if is_radio_mmio(address) {
        log::info!(
            "MMIO READ  pc=0x{:08x} address=0x{:08x} size={} value=0x{:08x}",
            pc,
            address,
            size,
            value
        );
    }
}

fn trace_mmio_write(pc, address, size, value) {
    if is_radio_mmio(address) {
        log::info!(
            "MMIO WRITE pc=0x{:08x} address=0x{:08x} size={} value=0x{:08x}",
            pc,
            address,
            size,
            value
        );
    }
}

fn is_radio_mmio(address) {
    (address >= 0x40058000 && address < 0x40070000)
        || (address >= 0x40022000 && address < 0x40024000)
}
