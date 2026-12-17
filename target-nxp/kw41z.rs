// Copyright 2024 Google LLC
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//     http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.

// Simplified peripheral model for NXP KW41Z.
// This model is designed to prevent infinite loops in the `BOARD_RfOscInit`
// C function and its subroutines by providing intelligent responses to
// register reads.

// Base addresses for the peripherals
const MCG_BASE: u64 = 0x40064000;
const RTC_BASE: u64 = 0x4003D000;
const RSIM_BASE: u64 = 0x4005A000;
const PORTA_BASE: u64 = 0x40049000;
const OSC0_BASE: u64 = 0x40065000;

// --- MCG (Multipurpose Clock Generator) ---
mod mcg {
    pub const C1_OFFSET: u64 = 0x0;
    pub const C2_OFFSET: u64 = 0x1;
    pub const C4_OFFSET: u64 = 0x3;
    pub const S_OFFSET: u64 = 0x6;
    pub const SC_OFFSET: u64 = 0x8;
    pub const C7_OFFSET: u64 = 0xc;

    // Bit masks for MCG_C1
    pub const C1_IREFS_MASK: u8 = 1 << 2;

    // Bit masks for MCG_C2
    pub const C2_IRCS_MASK: u8 = 1 << 0;

    // Bit masks for MCG_S
    pub const S_IRCST_MASK: u8 = 1 << 0;
    pub const S_CLKST_MASK: u8 = 0b11 << 2;
    pub const S_IREFST_MASK: u8 = 1 << 4;
    pub const S_OSCINIT0_MASK: u8 = 1 << 7;
}

#[derive(Default, Debug)]
pub struct Mcg {
    pub c1: u8,
    pub c2: u8,
    pub c4: u8,
    pub sc: u8,
    pub c7: u8,
}

impl Mcg {
    fn read(&self, offset: u64, _size: usize) -> u64 {
        match offset {
            mcg::C1_OFFSET => self.c1 as u64,
            mcg::C2_OFFSET => self.c2 as u64,
            mcg::C4_OFFSET => self.c4 as u64,
            mcg::SC_OFFSET => self.sc as u64,
            mcg::C7_OFFSET => self.c7 as u64,
            mcg::S_OFFSET => {
                // Mocked read of the status register to satisfy polling loops.
                let mut s = 0;

                // IREFST should be the opposite of the IREFS bit in c1.
                if (self.c1 & mcg::C1_IREFS_MASK) == 0 {
                    s |= mcg::S_IREFST_MASK;
                }

                // CLKST should indicate that the FLL is selected (0b00).

                // OSCINIT0 should be 1 to indicate the oscillator is ready.
                s |= mcg::S_OSCINIT0_MASK;

                // IRCST should reflect the IRCS bit in c2.
                if (self.c2 & mcg::C2_IRCS_MASK) != 0 {
                    s |= mcg::S_IRCST_MASK;
                }
                s as u64
            }
            _ => 0,
        }
    }

    fn write(&mut self, offset: u64, value: u64, _size: usize) {
        let value = value as u8;
        match offset {
            mcg::C1_OFFSET => self.c1 = value,
            mcg::C2_OFFSET => self.c2 = value,
            mcg::C4_OFFSET => self.c4 = value,
            mcg::SC_OFFSET => self.sc = value,
            mcg::C7_OFFSET => self.c7 = value,
            _ => {}
        }
    }
}

// --- RTC (Real-Time Clock) ---
mod rtc {
    pub const TSR_OFFSET: u64 = 0x0;
    pub const SR_OFFSET: u64 = 0x14;
    pub const CR_OFFSET: u64 = 0x18;

    // Bit masks for RTC_SR
    pub const SR_TIF_MASK: u32 = 1 << 0; // Time Invalid Flag
}

#[derive(Debug)]
pub struct Rtc {
    pub sr: u32,
    pub cr: u32,
}

impl Default for Rtc {
    fn default() -> Self {
        Self {
            // TIF bit is set by default to satisfy the initial polling loop.
            sr: rtc::SR_TIF_MASK,
            cr: 0,
        }
    }
}

impl Rtc {
    fn read(&self, offset: u64, _size: usize) -> u64 {
        match offset {
            rtc::SR_OFFSET => self.sr as u64,
            rtc::CR_OFFSET => self.cr as u64,
            _ => 0,
        }
    }

    fn write(&mut self, offset: u64, value: u64, _size: usize) {
        match offset {
            // Any write to TSR clears the TIF flag in SR.
            rtc::TSR_OFFSET => self.sr &= !rtc::SR_TIF_MASK,
            rtc::CR_OFFSET => self.cr = value as u32,
            _ => {}
        }
    }
}

// --- PORTA (Port A) ---
#[derive(Debug)]
pub struct Porta {
    regs: Vec<u8>,
}

impl Default for Porta {
    fn default() -> Self {
        Self {
            regs: vec![0; 0x100],
        }
    }
}

impl Porta {
    fn read(&self, offset: u64, size: usize) -> u64 {
        let offset = offset as usize;
        if offset + size > self.regs.len() {
            return 0;
        }
        match size {
            1 => self.regs[offset] as u64,
            2 => u16::from_le_bytes(self.regs[offset..offset + 2].try_into().unwrap()) as u64,
            4 => u32::from_le_bytes(self.regs[offset..offset + 4].try_into().unwrap()) as u64,
            _ => 0,
        }
    }

    fn write(&mut self, offset: u64, value: u64, size: usize) {
        let offset = offset as usize;
        if offset + size > self.regs.len() {
            return;
        }
        match size {
            1 => self.regs[offset] = value as u8,
            2 => self.regs[offset..offset + 2].copy_from_slice(&(value as u16).to_le_bytes()),
            4 => self.regs[offset..offset + 4].copy_from_slice(&(value as u32).to_le_bytes()),
            _ => {}
        }
    }
}

// --- OSC0 (Oscillator) ---
#[derive(Debug)]
pub struct Osc0 {
    regs: Vec<u8>,
}

impl Default for Osc0 {
    fn default() -> Self {
        Self {
            regs: vec![0; 0x100],
        }
    }
}

impl Osc0 {
    fn read(&self, offset: u64, size: usize) -> u64 {
        let offset = offset as usize;
        if offset + size > self.regs.len() {
            return 0;
        }
        match size {
            1 => self.regs[offset] as u64,
            2 => u16::from_le_bytes(self.regs[offset..offset + 2].try_into().unwrap()) as u64,
            4 => u32::from_le_bytes(self.regs[offset..offset + 4].try_into().unwrap()) as u64,
            _ => 0,
        }
    }

    fn write(&mut self, offset: u64, value: u64, size: usize) {
        let offset = offset as usize;
        if offset + size > self.regs.len() {
            return;
        }
        match size {
            1 => self.regs[offset] = value as u8,
            2 => self.regs[offset..offset + 2].copy_from_slice(&(value as u16).to_le_bytes()),
            4 => self.regs[offset..offset + 4].copy_from_slice(&(value as u32).to_le_bytes()),
            _ => {}
        }
    }
}

// --- RSIM (Radio System Integration Module) ---
mod rsim {
    pub const CONTROL_OFFSET: u64 = 0x0;
    pub const RF_OSC_CTRL_OFFSET: u64 = 0x6;
    pub const ANA_TRIM_OFFSET: u64 = 0xa;

    // Bit masks for RSIM_CONTROL
    pub const CONTROL_RF_OSC_READY_MASK: u32 = 1 << 26;
}

#[derive(Default, Debug)]
pub struct Rsim {
    pub control: u32,
    pub rf_osc_ctrl: u32,
    pub ana_trim: u32,
}

impl Rsim {
    fn read(&self, offset: u64, _size: usize) -> u64 {
        match offset {
            rsim::CONTROL_OFFSET => {
                // RF_OSC_READY must be 1 to prevent polling loop.
                (self.control | rsim::CONTROL_RF_OSC_READY_MASK) as u64
            }
            rsim::RF_OSC_CTRL_OFFSET => self.rf_osc_ctrl as u64,
            rsim::ANA_TRIM_OFFSET => self.ana_trim as u64,
            _ => 0,
        }
    }

    fn write(&mut self, offset: u64, value: u64, _size: usize) {
        let value = value as u32;
        match offset {
            rsim::CONTROL_OFFSET => self.control = value,
            rsim::RF_OSC_CTRL_OFFSET => self.rf_osc_ctrl = value,
            rsim::ANA_TRIM_OFFSET => self.ana_trim = value,
            _ => {}
        }
    }
}

// --- Top-Level KW41Z Device ---
#[derive(Default, Debug)]
pub struct Kw41z {
    pub mcg: Mcg,
    pub rtc: Rtc,
    pub rsim: Rsim,
    pub porta: Porta,
    pub osc0: Osc0,
}

impl Kw41z {
    pub fn new() -> Self {
        Self::default()
    }

    /// Dispatches a memory read to the corresponding peripheral.
    pub fn read(&self, address: u64, size: usize) -> u64 {
        match address {
            MCG_BASE..=MCG_BASE + 0xff => self.mcg.read(address - MCG_BASE, size),
            RTC_BASE..=RTC_BASE + 0xff => self.rtc.read(address - RTC_BASE, size),
            RSIM_BASE..=RSIM_BASE + 0xff => self.rsim.read(address - RSIM_BASE, size),
            PORTA_BASE..=PORTA_BASE + 0xff => self.porta.read(address - PORTA_BASE, size),
            OSC0_BASE..=OSC0_BASE + 0xff => self.osc0.read(address - OSC0_BASE, size),
            _ => 0,
        }
    }

    /// Dispatches a memory write to the corresponding peripheral.
    pub fn write(&mut self, address: u64, value: u64, size: usize) {
        match address {
            MCG_BASE..=MCG_BASE + 0xff => self.mcg.write(address - MCG_BASE, value, size),
            RTC_BASE..=RTC_BASE + 0xff => self.rtc.write(address - RTC_BASE, value, size),
            RSIM_BASE..=RSIM_BASE + 0xff => self.rsim.write(address - RSIM_BASE, value, size),
            PORTA_BASE..=PORTA_BASE + 0xff => self.porta.write(address - PORTA_BASE, value, size),
            OSC0_BASE..=OSC0_BASE + 0xff => self.osc0.write(address - OSC0_BASE, value, size),
            _ => {}
        }
    }
}
