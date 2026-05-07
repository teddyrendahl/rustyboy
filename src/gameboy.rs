use crate::{
    bus::{Bus, Interrupt},
    cartridge::Cartridge,
    cpu::Cpu,
    joypad::Button,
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

    /// Advance emulator until the next VBlank.
    pub fn advance(&mut self) {
        loop {
            let cycles = self.cpu.tick(&mut self.bus);
            let (vblank, lcd) = self.bus.ppu.tick(4 * (cycles as u32));
            if lcd {
                self.bus.request_interrupt(Interrupt::LcdStat);
            }
            self.bus.step_timer(cycles);
            // TODO: This should be available as a public method stream as well
            for byte in self.bus.serial.drain() {
                print!("{}", byte as char);
            }
            if vblank {
                self.bus.request_interrupt(Interrupt::VBlank);
                return;
            }
        }
    }

    pub fn press(&mut self, buttons: &[Button]) {
        if self.bus.joypad.press(buttons) {
            self.bus.request_interrupt(Interrupt::Joypad)
        }
    }

    pub fn get_frame(&self) -> &[u8; 160 * 144] {
        &self.bus.ppu.framebuffer
    }
}
