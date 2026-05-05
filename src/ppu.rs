enum Mode {
    Hblank = 0,
    VBlank = 1,
    Oam = 2,
    Drawing = 3,
}

const LINE_LENGTH: u32 = 456;
const VISIBLE_LINES: u8 = 144;
const TOTAL_LINES: u8 = 154;

pub struct Ppu {
    dots: u32,              // position within the current scanline (0–455)
    pub ly: u8,             // current scanline (0–153)
    pub lcdc: u8,           // 0xFF40 — LCD control
    stat: u8,               // 0xFF41 — LCD status (holds mode bits)
    pub lyc: u8,            // 0xFF45 — LY compare (add now, use in M2)
    pub vram: [u8; 0x2000], // 0x8000–0x9FFF
    pub oam: [u8; 0xA0],    // 0xFE00–0xFE9F
    pub scy: u8,
    pub scx: u8,
}

impl Ppu {
    fn enabled(&self) -> bool {
        self.lcdc >> 7 & 1 != 0
    }

    pub fn read_stat(&self) -> u8 {
        self.stat | 0x80 // but 7 alwasy set
    }

    pub fn write_stat(&mut self, value: u8) {
        self.stat = (self.stat & 0x07) | (value & 0x78);
    }
    fn set_mode(&mut self, mode: Mode) {
        self.stat = (self.stat & 0xFC) | ((mode as u8) & 0x03);
    }
    pub fn tick(&mut self, dots: u32) -> bool {
        if !self.enabled() {
            return false; // LCD off
        }
        self.dots += dots;

        // process if we are on a new line
        if self.dots >= LINE_LENGTH {
            self.dots -= LINE_LENGTH;
            self.ly += 1;

            match self.ly {
                // Set interrupt for VBlank
                VISIBLE_LINES => {
                    self.set_mode(Mode::VBlank);
                    return true;
                }
                // fresh frame
                TOTAL_LINES => {
                    self.ly = 0;
                }
                _ => {}
            }
        }
        // Set mode based on dots
        if self.ly < VISIBLE_LINES {
            let mode = match self.dots {
                0..80 => Mode::Oam,
                80..252 => Mode::Drawing,
                _ => Mode::Hblank,
            };
            self.set_mode(mode);
        }
        false
    }

    pub fn new() -> Self {
        let mut ppu = Ppu {
            dots: 0,
            ly: 0,
            lcdc: 0,
            stat: 0,
            lyc: 0,
            vram: [0; 8192],
            oam: [0; 160],
            scy: 0,
            scx: 0,
        };
        ppu.set_mode(Mode::Oam);
        ppu
    }
}
