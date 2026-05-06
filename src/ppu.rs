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
    pub bgp: u8,
    pub wx: u8,
    pub wy: u8,
    pub stat_line: bool,
    pub framebuffer: [u8; 160 * 144],
    pub win_line: u8,
}

impl Ppu {
    fn enabled(&self) -> bool {
        self.lcdc >> 7 & 1 != 0
    }

    fn bg_win_enabled(&self) -> bool {
        self.lcdc & 0x01 != 0
    }

    fn window_enabled(&self) -> bool {
        self.lcdc >> 5 & 1 != 0
    }

    pub fn read_stat(&self) -> u8 {
        self.stat | 0x80 // but 7 alwasy set
    }

    pub fn write_stat(&mut self, value: u8) -> bool {
        self.stat = (self.stat & 0x07) | (value & 0x78);
        self.maybe_interrupt()
    }
    fn set_mode(&mut self, mode: Mode) {
        self.stat = (self.stat & 0xFC) | ((mode as u8) & 0x03);
    }

    pub fn maybe_interrupt(&mut self) -> bool {
        let mode = self.stat & 0x03;
        let lyc_match = self.stat & 0x04 != 0;
        let new_line = (self.stat & 0x40 != 0 && lyc_match)
            || (self.stat & 0x20 != 0 && mode == Mode::Oam as u8)
            || (self.stat & 0x10 != 0 && mode == Mode::VBlank as u8)
            || (self.stat & 0x08 != 0 && mode == Mode::Hblank as u8);
        let irq = new_line && !self.stat_line;
        self.stat_line = new_line;
        irq
    }
    pub fn tick(&mut self, dots: u32) -> (bool, bool) {
        if !self.enabled() {
            return (false, false); // LCD off
        }
        self.dots += dots;
        let mut vlblank_interrupt = false;
        // process if we are on a new line
        if self.dots >= LINE_LENGTH {
            self.dots -= LINE_LENGTH;
            self.set_ly(self.ly + 1);

            match self.ly {
                // Set interrupt for VBlank
                VISIBLE_LINES => {
                    self.set_mode(Mode::VBlank);
                    vlblank_interrupt = true;
                }
                // fresh frame
                TOTAL_LINES => {
                    self.win_line = 0;
                    self.set_ly(0);
                }
                _ => {}
            };
        }
        // Set mode based on dots
        if self.ly < VISIBLE_LINES {
            let row = self.render_scanline();
            self.framebuffer[self.ly as usize * 160..][..160].copy_from_slice(&row);
            let mode = match self.dots {
                0..80 => Mode::Oam,
                80..252 => Mode::Drawing,
                _ => Mode::Hblank,
            };
            self.set_mode(mode);
        }
        (vlblank_interrupt, self.maybe_interrupt())
    }
    pub fn set_lyc(&mut self, value: u8) -> bool {
        self.lyc = value;
        self.update_lyc_flag();
        self.maybe_interrupt()
    }

    fn set_ly(&mut self, value: u8) {
        self.ly = value;
        self.update_lyc_flag();
    }
    fn update_lyc_flag(&mut self) {
        if self.ly == self.lyc {
            self.stat |= 0x04
        } else {
            self.stat &= !0x04
        };
    }

    fn tile_pixel(
        &self,
        tilemap_base: usize,
        tile_row: u8,
        tile_col: u8,
        tile_y: usize,
        bit: u8,
    ) -> u8 {
        let tile_idx = self.vram[tilemap_base + tile_row as usize * 32 + tile_col as usize];
        let tile_addr = if self.lcdc & 0x10 != 0 {
            tile_idx as usize * 16
        } else {
            (0x1000_i32 + tile_idx as i8 as i32 * 16) as usize
        };
        let byte0 = self.vram[tile_addr + tile_y * 2];
        let byte1 = self.vram[tile_addr + tile_y * 2 + 1];
        ((byte1 >> bit) & 1) << 1 | ((byte0 >> bit) & 1)
    }

    fn render_bg(&self) -> [u8; 160] {
        if !self.bg_win_enabled() {
            return [0; _];
        }
        let tilemap_base = if self.lcdc & 0x08 != 0 {
            0x1C00
        } else {
            0x1800
        };
        let tile_row = self.ly.wrapping_add(self.scy) / 8;
        let tile_y = (self.ly.wrapping_add(self.scy) & 7) as usize;
        (0_u8..160)
            .map(|x| {
                let bx = x.wrapping_add(self.scx);
                let color_id =
                    self.tile_pixel(tilemap_base, tile_row, bx / 8, tile_y, 7 - (bx & 7));
                (self.bgp >> (color_id * 2)) & 0x03
            })
            .collect::<Vec<_>>()
            .try_into()
            .unwrap()
    }

    fn render_window(&self) -> Option<[u8; 160]> {
        if !self.bg_win_enabled() || !self.window_enabled() || self.ly < self.wy {
            return None;
        }
        let win_x_start = self.wx.wrapping_sub(7);
        if win_x_start >= 160 {
            return None;
        }
        let tilemap_base = if self.lcdc & 0x40 != 0 {
            0x1C00
        } else {
            0x1800
        };
        let tile_row = self.win_line / 8;
        let tile_y = (self.win_line & 7) as usize;
        let mut row = [0u8; 160];
        for x in win_x_start..160 {
            let wx = x - win_x_start;
            let color_id = self.tile_pixel(tilemap_base, tile_row, wx / 8, tile_y, 7 - (wx & 7));
            row[x as usize] = (self.bgp >> (color_id * 2)) & 0x03;
        }
        Some(row)
    }

    fn render_scanline(&mut self) -> [u8; 160] {
        let mut row = self.render_bg();
        if let Some(win_row) = self.render_window() {
            let win_x_start = self.wx.wrapping_sub(7) as usize;
            row[win_x_start..].copy_from_slice(&win_row[win_x_start..]);
            self.win_line += 1;
        }
        row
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
            stat_line: false,
            wy: 0,
            wx: 0,
            bgp: 0,
            framebuffer: [0; _],
            win_line: 0,
        };
        ppu.set_mode(Mode::Oam);
        ppu
    }
}
