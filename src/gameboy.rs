use crate::{
    bus::{Bus, Interrupt},
    cartridge::Cartridge,
    cpu::Cpu,
};

pub struct GameBoy {
    cpu: Cpu,
    bus: Bus,
}

impl GameBoy {
    pub fn load(cartridge: Cartridge) -> Self {
        Self {
            cpu: Cpu::new(),
            bus: Bus::new(cartridge),
        }
    }

    pub fn run(&mut self) {
        loop {
            let cycles = self.cpu.tick(&mut self.bus);
            if self.bus.ppu.tick(4 * (cycles as u32)) {
                self.bus.request_interrupt(Interrupt::VBlank);
            }
            self.bus.step_timer(cycles);
            for byte in self.bus.serial.drain() {
                print!("{}", byte as char);
            }
        }
    }
}
