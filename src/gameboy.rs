use crate::{cartridge::Cartridge, cpu::Cpu};

pub struct GameBoy {
    cpu: Cpu,
}

impl GameBoy {
    pub fn load(cartridge: Cartridge) -> Self {
        Self {
            cpu: Cpu::new(cartridge),
        }
    }

    pub fn run(&mut self) {
        loop {
            self.cpu.tick();
        }
    }
}
