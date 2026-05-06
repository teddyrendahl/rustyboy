use minifb::{Scale, Window, WindowOptions};
use std::sync::mpsc::Receiver;

const PALETTE: [u32; 4] = [0x00FFFFFF, 0x00AAAAAA, 0x00555555, 0x00000000];

pub fn run(rx: Receiver<[u8; 160 * 144]>) {
    let mut window = Window::new(
        "rustyboy",
        160,
        144,
        WindowOptions {
            scale: Scale::X4,
            ..Default::default()
        },
    )
    .unwrap();
    window.set_target_fps(60);

    let mut rgb = vec![0u32; 160 * 144];
    while window.is_open() {
        if let Ok(frame) = rx.recv() {
            for (i, &shade) in frame.iter().enumerate() {
                rgb[i] = PALETTE[shade as usize & 3];
            }
            window.update_with_buffer(&rgb, 160, 144).unwrap();
        }
    }
}
