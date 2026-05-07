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
    pub obp0: u8,
    pub obp1: u8,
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

    fn obj_enabled(&self) -> bool {
        self.lcdc >> 1 & 1 != 0
    }

    fn obj_height(&self) -> u8 {
        if self.lcdc >> 2 & 1 != 0 { 16 } else { 8 }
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
                self.tile_pixel(tilemap_base, tile_row, bx / 8, tile_y, 7 - (bx & 7))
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
            row[x as usize] = self.tile_pixel(tilemap_base, tile_row, wx / 8, tile_y, 7 - (wx & 7));
        }
        Some(row)
    }

    fn render_scanline(&mut self) -> [u8; 160] {
        let mut bg_ids = self.render_bg();
        if let Some(win_row) = self.render_window() {
            let win_x_start = self.wx.wrapping_sub(7) as usize;
            bg_ids[win_x_start..].copy_from_slice(&win_row[win_x_start..]);
            self.win_line += 1;
        }

        let mut row = bg_ids.map(|id| (self.bgp >> (id * 2)) & 0x03);
        if self.obj_enabled() {
            let sprites = self.collect_sprites();
            let sprite_row = self.render_sprites(sprites);
            for i in 0..160 {
                if let Some((color_id, flags)) = sprite_row[i] {
                    if color_id == 0 || flags & 0x80 != 0 && bg_ids[i] != 0 {
                        continue;
                    }
                    let palette = if flags & 0x10 != 0 {
                        self.obp1
                    } else {
                        self.obp0
                    };
                    row[i] = (palette >> (color_id * 2)) & 0x03;
                }
            }
        }
        row
    }

    fn collect_sprites(&self) -> Vec<Sprite> {
        (0..40)
            .filter_map(|i| {
                let oam_offset = i * 4;
                let sprite = Sprite {
                    y: self.oam[oam_offset],
                    x: self.oam[oam_offset + 1],
                    tile: self.oam[oam_offset + 2],
                    flags: self.oam[oam_offset + 3],
                    oam_idx: i as u8,
                };
                if self.ly >= sprite.top() && self.ly < sprite.top().wrapping_add(self.obj_height())
                {
                    Some(sprite)
                } else {
                    None
                }
            })
            .take(10)
            .collect()
    }

    fn render_sprites(&self, mut sprites: Vec<Sprite>) -> [Option<(u8, u8)>; 160] {
        let mut line = [None; 160];
        sprites.sort_by(|a, b| b.x.cmp(&a.x).then(b.oam_idx.cmp(&a.oam_idx)));
        for sprite in sprites {
            for px in 0u8..8 {
                let sx = sprite.left().wrapping_add(px);
                if sx >= 160 {
                    continue;
                }
                let tile_px = if sprite.x_flip() { 7 - px } else { px };
                let row = if sprite.y_flip() {
                    self.obj_height() - 1 - (self.ly - sprite.top())
                } else {
                    self.ly - sprite.top()
                };
                let tile = if self.obj_height() == 16 {
                    if row < 8 {
                        sprite.tile & 0xFE
                    } else {
                        sprite.tile | 0x01
                    }
                } else {
                    sprite.tile
                };
                let row_in_tile = (row % 8) as usize;
                let tile_addr = tile as usize * 16;
                let byte0 = self.vram[tile_addr + row_in_tile * 2];
                let byte1 = self.vram[tile_addr + row_in_tile * 2 + 1];
                let bit = 7 - tile_px;
                let color_id = ((byte1 >> bit) & 1) << 1 | ((byte0 >> bit) & 1);
                line[sx as usize] = Some((color_id, sprite.flags));
            }
        }
        line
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
            obp0: 0,
            obp1: 0,
            framebuffer: [0; _],
            win_line: 0,
        };
        ppu.set_mode(Mode::Oam);
        ppu
    }
}

struct Sprite {
    x: u8,       // raw OAM byte 1 (screen left = x - 8)
    y: u8,       // raw OAM byte 0 (screen top = y - 16)
    tile: u8,    // OAM byte 2
    flags: u8,   // OAM byte 3
    oam_idx: u8, // position in OAM (0–39), used for tie-breaking
}

impl Sprite {
    fn top(&self) -> u8 {
        self.y.wrapping_sub(16)
    }

    fn left(&self) -> u8 {
        self.x.wrapping_sub(8)
    }
    fn x_flip(&self) -> bool {
        self.flags & 0x20 != 0
    }

    fn y_flip(&self) -> bool {
        self.flags & 0x40 != 0
    }
}
