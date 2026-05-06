use std::sync::mpsc::SyncSender;

use crate::{
    bus::{Bus, Interrupt},
    cartridge::Cartridge,
    cpu::Cpu,
};

pub struct GameBoy {
    cpu: Cpu,
    bus: Bus,
    frame_tx: Option<SyncSender<[u8; 160 * 144]>>,
}

impl GameBoy {
    pub fn load(cartridge: Cartridge) -> Self {
        Self {
            cpu: Cpu::new(),
            bus: Bus::new(cartridge),
            frame_tx: None,
        }
    }

    pub fn with_frame_tx(mut self, tx: SyncSender<[u8; 160 * 144]>) -> Self {
        self.frame_tx = Some(tx);
        self
    }

    pub fn run(&mut self) {
        loop {
            let cycles = self.cpu.tick(&mut self.bus);
            let (vblank, lcd) = self.bus.ppu.tick(4 * (cycles as u32));
            if vblank {
                self.bus.request_interrupt(Interrupt::VBlank);
                if let Some(ref tx) = self.frame_tx
                    && tx.send(self.bus.ppu.framebuffer).is_err() {
                        break;
                    }
            }
            if lcd {
                self.bus.request_interrupt(Interrupt::LcdStat);
            }
            self.bus.step_timer(cycles);
            for byte in self.bus.serial.drain() {
                print!("{}", byte as char);
            }
        }
    }
}
