use std::sync::Mutex;

// The emulator advances peripheral time in basic-block ticks rather than CPU
// clock cycles. Calibrate one BLE 1.25 ms connection-time unit to the same 4096
// ticks that previously reproduced the first KW41Z connection anchor, then let
// WFI fast-forward directly to the pending deadline. This keeps event ordering
// and CONNECT_REQ-derived timing without tying radio progress to an OSA task.
const CONNECTION_TIME_UNIT_TICKS: usize = 4096;
const BTLE_REGISTER_COUNT: usize = 0x400;

#[derive(Debug)]
struct BtleState {
    registers: [u16; BTLE_REGISTER_COUNT],
    rx_fifo: Vec<u8>,
    rx_offset: usize,
}

impl Default for BtleState {
    fn default() -> Self {
        Self {
            registers: [0; BTLE_REGISTER_COUNT],
            rx_fifo: Vec::new(),
            rx_offset: 0,
        }
    }
}

static BTLE_STATE: Mutex<BtleState> = Mutex::new(BtleState {
    registers: [0; BTLE_REGISTER_COUNT],
    rx_fifo: Vec::new(),
    rx_offset: 0,
});

pub fn reset_btle_state() {
    *BTLE_STATE.lock().unwrap() = BtleState::default();
}

pub fn read_btle_register(offset: usize) -> usize {
    BTLE_STATE
        .lock()
        .unwrap()
        .registers
        .get(offset / 2)
        .copied()
        .unwrap_or(0) as usize
}

pub fn write_btle_register(offset: usize, value: usize) {
    let mut state = BTLE_STATE.lock().unwrap();
    let value = value as u16;
    if offset == 0x10 {
        // Advertising-result bits are acknowledged by writing the value read
        // from this register. Once all detailed results are clear, hardware no
        // longer reports advertising interrupt type 1 in global status 0x04.
        state.registers[0x10 / 2] &= !value;
        if state.registers[0x10 / 2] == 0 {
            state.registers[0x04 / 2] &= !1;
        }
    } else if offset == 0x54 {
        // Connection-zero result/status is also W1C. This target currently
        // materializes only connection index zero, so clearing its last detail
        // bit also deasserts global connection interrupt type 8.
        state.registers[0x54 / 2] &= !value;
        if state.registers[0x54 / 2] == 0 {
            state.registers[0x04 / 2] &= !8;
        }
    } else if let Some(register) = state.registers.get_mut(offset / 2) {
        if matches!(offset, 0x04 | 0x96) {
            *register &= !value;
        } else {
            *register = value;
        }
    }
}

pub fn set_btle_register_bits(offset: usize, bits: usize) {
    let mut state = BTLE_STATE.lock().unwrap();
    if let Some(register) = state.registers.get_mut(offset / 2) {
        *register |= bits as u16;
    }
}

pub fn clear_btle_register_bits(offset: usize, bits: usize) {
    let mut state = BTLE_STATE.lock().unwrap();
    if let Some(register) = state.registers.get_mut(offset / 2) {
        *register &= !(bits as u16);
    }
}

pub fn materialize_connection_rx(fifo: Vec<u8>, first_anchor: bool, acknowledge: bool) {
    let mut state = BTLE_STATE.lock().unwrap();
    state.rx_fifo = fifo;
    state.rx_offset = 0;
    state.registers[0x04 / 2] |= 8;
    state.registers[0x58 / 2] = 1;
    state.registers[0x56 / 2] = (state.registers[0x56 / 2] & 0x0fff) | 0x1000;
    state.registers[0x54 / 2] |= 0x40 | if first_anchor { 2 } else { 0 };
    if acknowledge {
        state.registers[0x96 / 2] |= 0x10;
        state.registers[0x94 / 2] &= !0x10;
    }
}

pub fn read_connection_rx_fifo(fifo_offset: usize, length: usize) -> Vec<u8> {
    let mut state = BTLE_STATE.lock().unwrap();
    if fifo_offset != 0x400 || state.rx_fifo.is_empty() {
        return vec![0; length];
    }
    let mut output = vec![0; length];
    for (index, byte) in output.iter_mut().enumerate() {
        if let Some(value) = state.rx_fifo.get(state.rx_offset + index) {
            *byte = *value;
        }
    }
    state.rx_offset += length;
    if state.rx_offset >= state.rx_fifo.len() {
        state.rx_fifo.clear();
        state.rx_offset = 0;
        state.registers[0x56 / 2] &= 0x0fff;
    }
    output
}

pub fn load_connect_request(packet: &[u8]) -> bool {
    if packet.len() < 36 || packet[0] & 0x0f != 5 || packet[1] != 34 {
        return false;
    }
    let mut state = BTLE_STATE.lock().unwrap();
    let read_u16 = |offset| u16::from_le_bytes([packet[offset], packet[offset + 1]]);
    state.registers[0x34 / 2] = read_u16(2);
    state.registers[0x36 / 2] = read_u16(4);
    state.registers[0x38 / 2] = read_u16(6);
    state.registers[0x0c / 2] =
        (state.registers[0x0c / 2] & 0x07ff) | (((packet[0] >> 6) as u16 & 1) << 15);
    for (register, packet_offset) in [
        (0x40, 14),
        (0x42, 16),
        (0x44, 30),
        (0x46, 32),
        (0x80, 24),
        (0x82, 28),
        (0x84, 26),
        (0x1e8, 22),
    ] {
        state.registers[register / 2] = read_u16(packet_offset);
    }
    state.registers[0x48 / 2] = packet[34] as u16;
    let hop_sca = packet[35];
    state.registers[0xf4 / 2] = (((hop_sca & 0x1f) << 3) | (hop_sca >> 5)) as u16;
    state.registers[0x1e4 / 2] = packet[21] as u16;
    true
}

/// One pending BTLE radio event measured in emulator basic blocks.
///
/// Advertising and connection events use separate instances because they are
/// armed and acknowledged by different controller operations. Sharing this
/// implementation removes duplicated timer code without collapsing two
/// independent pieces of hardware-visible state into a periodic generic IRQ.
#[derive(Debug, Default)]
struct RadioEventClock {
    now: usize,
    deadline: Option<usize>,
    interrupt_pending: bool,
}

impl RadioEventClock {
    fn reset(&mut self) {
        *self = Self::default();
    }

    fn arm(&mut self, delay_ticks: usize) {
        self.deadline = Some(self.now.saturating_add(delay_ticks.max(1)));
        self.interrupt_pending = false;
    }

    fn cancel(&mut self) {
        self.deadline = None;
        self.interrupt_pending = false;
    }

    fn next_interval(&mut self, now: usize) -> Option<usize> {
        self.now = now;
        self.deadline
            .map(|deadline| deadline.saturating_sub(self.now))
    }

    fn take_due(&mut self, now: usize) -> bool {
        self.now = now;
        if self.deadline.is_some_and(|deadline| deadline <= self.now) {
            self.deadline = None;
            self.interrupt_pending = true;
            return true;
        }
        false
    }

    fn take_on_sleep(&mut self, now: usize) -> bool {
        self.now = now;
        if let Some(deadline) = self.deadline.take() {
            // A sleeping Cortex-M consumes no firmware basic blocks. Advance
            // this peripheral clock to its already armed radio deadline.
            self.now = deadline;
            self.interrupt_pending = true;
            return true;
        }
        false
    }

    fn take_interrupt(&mut self) -> bool {
        let pending = self.interrupt_pending;
        self.interrupt_pending = false;
        pending
    }
}

static ADVERTISING_EVENT_CLOCK: Mutex<RadioEventClock> = Mutex::new(RadioEventClock {
    now: 0,
    deadline: None,
    interrupt_pending: false,
});

static CONNECTION_EVENT_CLOCK: Mutex<RadioEventClock> = Mutex::new(RadioEventClock {
    now: 0,
    deadline: None,
    interrupt_pending: false,
});

pub fn reset_advertising_event_clock() {
    ADVERTISING_EVENT_CLOCK.lock().unwrap().reset();
}

pub fn arm_advertising_event(delay_ticks: usize) {
    ADVERTISING_EVENT_CLOCK.lock().unwrap().arm(delay_ticks);
}

pub fn cancel_advertising_event() {
    ADVERTISING_EVENT_CLOCK.lock().unwrap().cancel();
}

pub fn next_advertising_event_interval(now: usize) -> Option<usize> {
    ADVERTISING_EVENT_CLOCK.lock().unwrap().next_interval(now)
}

pub fn take_due_advertising_event(now: usize) -> bool {
    ADVERTISING_EVENT_CLOCK.lock().unwrap().take_due(now)
}

pub fn take_advertising_event_on_sleep(now: usize) -> bool {
    ADVERTISING_EVENT_CLOCK.lock().unwrap().take_on_sleep(now)
}

pub fn take_advertising_event_interrupt() -> bool {
    ADVERTISING_EVENT_CLOCK.lock().unwrap().take_interrupt()
}

pub fn reset_connection_event_clock() {
    CONNECTION_EVENT_CLOCK.lock().unwrap().reset();
}

pub fn arm_connection_event(delay_units: usize) {
    let delay_ticks = delay_units
        .max(1)
        .saturating_mul(CONNECTION_TIME_UNIT_TICKS);
    CONNECTION_EVENT_CLOCK.lock().unwrap().arm(delay_ticks);
    log::info!(
        "KW41Z BTLE connection event armed: {} unit(s), {} virtual ticks",
        delay_units,
        delay_ticks
    );
}

pub fn next_connection_event_interval(now: usize) -> Option<usize> {
    CONNECTION_EVENT_CLOCK.lock().unwrap().next_interval(now)
}

pub fn take_due_connection_event(now: usize) -> bool {
    CONNECTION_EVENT_CLOCK.lock().unwrap().take_due(now)
}

pub fn take_connection_event_on_sleep(now: usize) -> bool {
    CONNECTION_EVENT_CLOCK.lock().unwrap().take_on_sleep(now)
}

pub fn take_connection_event_interrupt() -> bool {
    CONNECTION_EVENT_CLOCK.lock().unwrap().take_interrupt()
}
