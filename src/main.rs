mod bus;
mod cartridge;
mod cpu;
mod gameboy;
mod ppu;
mod serial;
mod timer;

use crate::{cartridge::Cartridge, gameboy::GameBoy};

fn main() {
    let path = std::env::args().nth(1).expect("usage: rom.gbc");
    let cart = Cartridge::load(&path).expect("failed to load ROM");
    println!("Loaded {:?}", cart.title());
    let mut gb = GameBoy::load(cart);
    gb.run();
}
