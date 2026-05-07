use rustyboy::{Cartridge, GameBoy};

#[cfg(feature = "window")]
mod window;

fn main() {
    let path = std::env::args().nth(1).expect("usage: rom.gbc");
    let cart = Cartridge::load(&path).expect("failed to load ROM");
    let gb = GameBoy::load(cart);

    #[cfg(feature = "window")]
    {
        window::Window::new(gb).run()
    }

    #[cfg(not(feature = "window"))]
    {
        let mut gb = gb;
        loop {
            gb.advance()
        }
    }
}
