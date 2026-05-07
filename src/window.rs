use minifb::{Key, Scale, Window as MfbWindow, WindowOptions};

use rustyboy::{Button, GameBoy};

const PALETTE: [u32; 4] = [0x00FFFFFF, 0x00AAAAAA, 0x00555555, 0x00000000];

fn key_to_button(key: &Key) -> Option<Button> {
    match key {
        Key::Right => Some(Button::Right),
        Key::Left => Some(Button::Left),
        Key::Up => Some(Button::Up),
        Key::Down => Some(Button::Down),
        Key::Z => Some(Button::A),
        Key::X => Some(Button::B),
        Key::Enter => Some(Button::Select),
        Key::Space => Some(Button::Start),
        _ => None,
    }
}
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

    pub fn pressed_keys(&self) -> Vec<Button> {
        self.win
            .get_keys()
            .iter()
            .filter_map(key_to_button)
            .collect()
    }

    pub fn run(&mut self) {
        while self.win.is_open() {
            self.gb.press(&self.pressed_keys());
            self.gb.advance();
            for (i, &shade) in self.gb.get_frame().iter().enumerate() {
                self.pixels[i] = PALETTE[shade as usize & 3];
            }
            self.win.update_with_buffer(&self.pixels, 160, 144).unwrap();
        }
    }
}
