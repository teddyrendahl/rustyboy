use minifb::{Scale, Window as MfbWindow, WindowOptions};

use rustyboy::GameBoy;

const PALETTE: [u32; 4] = [0x00FFFFFF, 0x00AAAAAA, 0x00555555, 0x00000000];

pub struct Window {
    gb: GameBoy,
    win: MfbWindow,
    pixels: [u32; 160 * 144],
}

impl Window {
    pub fn new(gb: GameBoy) -> Self {
        let mut win = MfbWindow::new(
            "rustyboy",
            160,
            144,
            WindowOptions {
                scale: Scale::X4,
                ..Default::default()
            },
        )
        .unwrap();
        win.set_target_fps(60);
        Self {
            gb,
            win,
            pixels: [0; _],
        }
    }

    pub fn run(&mut self) {
        while self.win.is_open() {
            //self.gb.set_buttons(self.read_keys());
            self.gb.advance();
            for (i, &shade) in self.gb.get_frame().iter().enumerate() {
                self.pixels[i] = PALETTE[shade as usize & 3];
            }
            self.win.update_with_buffer(&self.pixels, 160, 144).unwrap();
        }
    }
}
