pub struct Serial {
    pub sb: u8,
    pub sc: u8,
    buffer: Vec<u8>,
}

impl Serial {
    pub fn new() -> Serial {
        Serial {
            sb: 0,
            sc: 0,
            buffer: vec![],
        }
    }

    pub fn write_sc(&mut self, value: u8) -> bool {
        if value & 0x80 != 0 {
            self.buffer.push(self.sb);
            self.sc = value & 0x7F;
            true
        } else {
            self.sc = value;
            false
        }
    }

    pub fn drain(&mut self) -> Vec<u8> {
        std::mem::take(&mut self.buffer)
    }
}
