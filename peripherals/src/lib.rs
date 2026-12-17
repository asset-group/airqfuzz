use std::cell::UnsafeCell;
use std::collections::HashMap;
use std::fmt::Debug;
use std::fmt::Write;
use std::fs;
use std::io::Read;
use std::num::ParseIntError;
use std::rc::Rc;

use anyhow::Result;
use endiannezz::Primitive;
use pyo3::prelude::*; // Import PyO3 functionality
use pyo3::sync::GILOnceCell;
use qemu_rs::{qcontrol, qcontrol_mut, Address};
use svd_parser as svd;

pub mod config;
pub mod kw41z;
pub mod nrf52;
pub mod nrf52_egu;
pub mod nrf52_ppi;
pub mod nrf52_radio;
pub mod nrf52_rtc;
pub mod nrf52_timer;

const PERIPHERAL_BASE: u32 = 0x4000_0000;
const PERIPHERAL_SPACING_SHIFT: u32 = 12;
const PERIPHERAL_SIZE: usize = 64;

pub fn svd_parse_file(file_path: &str) -> Result<svd::svd::Device> {
    let mut file = fs::File::open(file_path)?;
    let xml = &mut String::new();

    file.read_to_string(xml)?;
    svd::parse(xml).map_err(|e| anyhow::anyhow!("Failed to parse SVD file: {}", e))
}

pub fn svd_to_dict(device: &svd::svd::Device, verbose: bool) -> HashMap<u32, String> {
    let mut regs: HashMap<u32, String> = HashMap::new();

    for peripheral in device.peripherals.iter() {
        if verbose {
            log::info!(
                "Peripheral: {}, Base Address: {:08X}",
                peripheral.name,
                peripheral.base_address
            );
        }
        for register in peripheral.registers() {
            if verbose {
                log::info!(
                    "--> Register: {}, Address: {:08X}, Desc:{:?}",
                    register.name,
                    register.address_offset as u64 + peripheral.base_address,
                    register.description
                );
            }
            regs.insert(
                register.address_offset + peripheral.base_address as u32,
                format!(
                    "{}.{} (0x{:08X})",
                    peripheral.name,
                    register.name,
                    register.address_offset + peripheral.base_address as u32
                ),
            );
        }
    }

    return regs;
}

pub trait Peripheral: Debug {
    fn write_register(&mut self, address: u32, value: u32);
    fn read_register(&mut self, address: u32) -> u32;
    fn reset(&mut self);
    fn start_address(&self) -> u32;
    fn step(&mut self, _pc: u32, _cycles: usize) {}
    fn name(&self) -> &str {
        "Unknown"
    }
}

pub struct PeripheralManager {
    peripherals: Vec<Option<Rc<UnsafeCell<dyn Peripheral>>>>,
}
impl PeripheralManager {
    pub fn new() -> Self {
        let mut peripherals: Vec<Option<Rc<UnsafeCell<dyn Peripheral>>>> = vec![];
        peripherals.resize_with(PERIPHERAL_SIZE, || None);
        PeripheralManager { peripherals }
    }

    pub fn new_ref() -> Rc<UnsafeCell<Self>> {
        Rc::new(UnsafeCell::new(Self::new()))
    }

    pub fn add_peripheral<P: Peripheral + 'static>(&mut self, peripheral: P) {
        let address = peripheral.start_address();
        if address < PERIPHERAL_BASE {
            return;
        }

        let index = ((address - PERIPHERAL_BASE) >> PERIPHERAL_SPACING_SHIFT) as usize;
        if index < self.peripherals.len() {
            self.peripherals[index] = Some(Rc::new(UnsafeCell::new(peripheral)));
        }
    }

    pub fn add_peripheral_ref(&mut self, peripheral: Rc<UnsafeCell<dyn Peripheral>>) {
        let address = unsafe { (*peripheral.get()).start_address() };
        // Check if the address is within the valid range for peripherals
        if address < PERIPHERAL_BASE {
            return;
        }

        let index = ((address - PERIPHERAL_BASE) >> PERIPHERAL_SPACING_SHIFT) as usize;
        if index < self.peripherals.len() {
            self.peripherals[index] = Some(peripheral);
        }
    }

    pub fn get_peripheral(&mut self, address: u32) -> Option<&Rc<UnsafeCell<dyn Peripheral>>> {
        if address < PERIPHERAL_BASE {
            return None;
        }

        let index = ((address - PERIPHERAL_BASE) >> PERIPHERAL_SPACING_SHIFT) as usize;
        if index < self.peripherals.len() {
            if let Some(peripheral) = self.peripherals[index].as_ref() {
                return Some(peripheral);
            }
        }
        None
    }

    pub fn get_peripheral_read(&self, address: u32) -> Option<&Rc<UnsafeCell<dyn Peripheral>>> {
        if address < PERIPHERAL_BASE {
            return None;
        }

        let index = ((address - PERIPHERAL_BASE) >> PERIPHERAL_SPACING_SHIFT) as usize;
        if index < self.peripherals.len() {
            if let Some(peripheral) = self.peripherals[index].as_ref() {
                return Some(peripheral);
            }
        }
        None
    }

    pub fn get_peripheral_name(&self, address: u32) -> String {
        if let Some(peripheral) = self.get_peripheral_read(address) {
            return unsafe { (*peripheral.get()).name().to_string() };
        }
        "Unknown".to_string()
    }

    pub fn write_register(&mut self, address: u32, value: u32) -> Result<(), ()> {
        if let Some(peripheral) = self.get_peripheral(address) {
            unsafe {
                (*peripheral.get()).write_register(address, value);
            }
            return Ok(());
        }
        Err(())
    }

    pub fn read_register(&mut self, address: u32) -> Option<u32> {
        // TODO: remove this special case
        if address >= 0x4001_F000 && address < 0x4002_0000 {
            // This is a special case for the PPI peripheral
            log::info!("Reading from PPI peripheral at address {:#X}", address);
            return None;
        }

        if let Some(peripheral) = self.get_peripheral(address) {
            return Some(unsafe { (*peripheral.get()).read_register(address) });
        }
        None
    }

    pub fn reset(&mut self) {
        for peripheral in &mut self.peripherals {
            if let Some(p) = peripheral.as_mut() {
                unsafe { (*p.get()).reset() };
            }
        }
    }

    pub fn step(&mut self, pc: u32, cycles: usize) {
        for peripheral in &mut self.peripherals {
            if let Some(p) = peripheral.as_mut() {
                unsafe { (*p.get()).step(pc, cycles) };
            }
        }
    }
}

impl Debug for PeripheralManager {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PeripheralManager")
            .field("peripherals", &self.peripherals)
            .finish()
    }
}
impl Default for PeripheralManager {
    fn default() -> Self {
        PeripheralManager::new()
    }
}

// Read Write operations
fn memory_write<T: Primitive<Buf = [u8; N]> + Debug, const N: usize>(
    address: Address,
    value: T,
) -> Result<()> {
    let result = qcontrol_mut().write::<T, N>(address, value);
    match &result {
        Ok(()) => {
            log::trace!("write({:#x?}, {:#x?})", address, value);
        }
        Err(err) => {
            log::warn!("write({:#x?}, {:#x?}) failed: {:?}", address, value, err);
        }
    };

    result
}

fn memory_read<T: Primitive<Buf = [u8; N]> + Default + Debug, const N: usize>(
    address: Address,
) -> Result<T> {
    let result = qcontrol().read::<T, N>(address);
    match &result {
        Ok(value) => {
            log::trace!("read({:#x?}) -> {:#x?}", address, value);
        }
        Err(err) => {
            log::warn!("read({:#x?}) failed: {:?}", address, err);
        }
    }

    result
}

fn memory_read_buffer(addr: u32, length: usize) -> Result<Vec<u8>> {
    let mut pkt_data = Vec::with_capacity(length);
    for idx in 0..length {
        pkt_data.push(memory_read(addr + (idx as u32))?);
    }
    return Ok(pkt_data);
}

fn decode_hex(s: &str) -> Result<Vec<u8>, ParseIntError> {
    (0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&s[i..i + 2], 16))
        .collect()
}

fn encode_hex(bytes: Vec<u8>) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        _ = write!(&mut s, "{:02x}", b);
    }

    return s;
}

const PROTO_BLE: &str = "ble";
const SUPPORTED_PROTOCOLS: &[&str] = &[PROTO_BLE];
static PY_MODULE: GILOnceCell<Py<PyModule>> = GILOnceCell::new();

fn parse_packet(
    proto_name: String,
    packet: String,
    direction: u8,
    channel_mode: bool,
    show_pkt: bool,
) -> String {
    Python::with_gil(|py| -> Result<String, String> {
        if !SUPPORTED_PROTOCOLS.contains(&proto_name.as_str()) {
            return Err(format!("Protocol Name not found: {proto_name}"));
        }

        let parse_fcn = match proto_name.as_str() {
            PROTO_BLE => {
                let module = bt_module(py);
                Ok(module.getattr("parse_ble_packet").unwrap())
            }
            _ => Err("Protocol Function not found: parse_ble_packet"),
        }?;

        Ok(parse_fcn
            .call1((packet, direction, channel_mode, show_pkt))
            .unwrap()
            .extract()
            .unwrap())
    })
    .unwrap()
}

fn bt_module(py: Python<'_>) -> &Bound<'_, PyModule> {
    PY_MODULE
        .get_or_init(py, || {
            PyModule::from_code_bound(
                py,
                fs::read_to_string("scripts/ble_stack.py").unwrap().as_str(),
                "ble_stack.py",
                "ble_stack",
            )
            .unwrap()
            .unbind()
        })
        .bind(py)
}
