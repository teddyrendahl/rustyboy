mod bus;
mod cartridge;
mod cpu;
mod gameboy;
mod ppu;
mod serial;
mod timer;

use crate::{cartridge::Cartridge, gameboy::GameBoy};

#[cfg(feature = "window")]
mod window;

fn main() {
    let path = std::env::args().nth(1).expect("usage: rom.gbc");
    let cart = Cartridge::load(&path).expect("failed to load ROM");
    let mut gb = GameBoy::load(cart);

    #[cfg(feature = "window")]
    {
        let (tx, rx) = std::sync::mpsc::sync_channel(1);
        gb = gb.with_frame_tx(tx);
        std::thread::spawn(move || gb.run());
        window::run(rx);
    }

    #[cfg(not(feature = "window"))]
    gb.run();
}
