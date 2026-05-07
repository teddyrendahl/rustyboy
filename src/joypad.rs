#[derive(Debug, Copy, Clone)]
#[repr(u8)]
pub enum Button {
    Right = 0x01,
    Left = 0x02,
    Up = 0x04,
    Down = 0x08,
    A = 0x10,
    B = 0x20,
    Select = 0x40,
    Start = 0x80,
}

pub struct Joypad {
    state: u8,    // pressed bitmask
    selector: u8, // bits 5:4 from CPU writes; 0 = group selected
}

impl Joypad {
    pub fn read(&self) -> u8 {
        let dpad = self.state & 0x0F; // Right/Left/Up/Down → bits 0-3 directly
        let btns = self.state >> 4; // A/B/Select/Start → bits 0-3 after shift
        let mut nibble = 0x0F; // all high (active-low: unpressed)
        if self.selector & 0x20 == 0 {
            nibble &= !btns;
        }
        if self.selector & 0x10 == 0 {
            nibble &= !dpad;
        }
        0xC0 | (self.selector & 0x30) | nibble
    }

    pub fn write(&mut self, val: u8) {
        self.selector = val & 0x30;
    }
    pub fn new() -> Self {
        Self {
            state: 0,
            selector: 0x30,
        }
    }
    pub fn press(&mut self, buttons: &[Button]) -> bool {
        let new_state = buttons.iter().fold(0u8, |acc, b| acc | *b as u8);
        let newly_pressed = new_state & !self.state;
        self.state = new_state;
        newly_pressed != 0
    }
}
