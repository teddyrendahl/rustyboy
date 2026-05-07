use crate::{cartridge::Cartridge, joypad::Joypad, ppu::Ppu, serial::Serial, timer::Timer};

// Memory map constants
const ROM_BANK0_START: u16 = 0x0000;
const ROM_BANK0_END: u16 = 0x3FFF;
const ROM_BANKN_START: u16 = 0x4000;
const ROM_BANKN_END: u16 = 0x7FFF;
const VRAM_START: u16 = 0x8000;
const VRAM_END: u16 = 0x9FFF;
const EXTRAM_START: u16 = 0xA000;
const EXTRAM_END: u16 = 0xBFFF;
const WRAM_START: u16 = 0xC000;
const WRAM_END: u16 = 0xDFFF;
const ECHO_START: u16 = 0xE000;
const ECHO_END: u16 = 0xFDFF;
const OAM_START: u16 = 0xFE00;
const OAM_END: u16 = 0xFE9F;
const FORBIDDEN_START: u16 = 0xFEA0;
const FORBIDDEN_END: u16 = 0xFEFF;
pub const IO_START: u16 = 0xFF00;
const JOYP_ADDR: u16 = 0xFF00;
const IO_END: u16 = 0xFF7F;
const HRAM_START: u16 = 0xFF80;
const HRAM_END: u16 = 0xFFFE;
pub const IE_ADDR: u16 = 0xFFFF;
pub const IF_ADDR: u16 = 0xFF0F;
const DIV_ADDR: u16 = 0xFF04;
const TIMA_ADDR: u16 = 0xFF05;
const TMA_ADDR: u16 = 0xFF06;
const TAC_ADDR: u16 = 0xFF07;
const SB_ADDR: u16 = 0xFF01;
const SC_ADDR: u16 = 0xFF02;
const LCDC_ADDR: u16 = 0xFF40;
const STAT_ADDR: u16 = 0xFF41;
const SCY_ADDR: u16 = 0xFF42;
const SCX_ADDR: u16 = 0xFF43;
const LY_ADDR: u16 = 0xFF44;
const LYC_ADDR: u16 = 0xFF45;
const BGP_ADDR: u16 = 0xFF47;
const OBP0_ADDR: u16 = 0xFF48;
const OBP1_ADDR: u16 = 0xFF49;
const WY_ADDR: u16 = 0xFF4A;
const WX_ADDR: u16 = 0xFF4B;

pub struct Bus {
    wram: [u8; 0x2000],
    hram: [u8; 0x7F],
    ie: u8,
    pub if_: u8,
    cart: Cartridge,
    timer: Timer,
    pub serial: Serial,
    pub ppu: Ppu,
    pub joypad: Joypad,
}

#[allow(dead_code)]
pub enum Interrupt {
    VBlank = 0,
    LcdStat = 1,
    Timer = 2,
    Serial = 3,
    Joypad = 4,
}

impl Bus {
    pub fn read(&self, addr: u16) -> u8 {
        #[allow(clippy::match_overlapping_arm)]
        match addr {
            ROM_BANK0_START..=ROM_BANK0_END => self.cart.data[addr as usize],
            ROM_BANKN_START..=ROM_BANKN_END => self.cart.data[addr as usize],
            VRAM_START..=VRAM_END => self.ppu.vram[(addr - VRAM_START) as usize],
            EXTRAM_START..=EXTRAM_END => 0xFF, // stubbed until MBC
            WRAM_START..=WRAM_END => self.wram[(addr - WRAM_START) as usize],
            ECHO_START..=ECHO_END => self.wram[(addr - ECHO_START) as usize],
            OAM_START..=OAM_END => self.ppu.oam[(addr - OAM_START) as usize],
            FORBIDDEN_START..=FORBIDDEN_END => 0xFF,
            IF_ADDR => self.if_ | 0xE0, // bits 5-7 always read as 1 on DMG
            DIV_ADDR => (self.timer.internal_counter >> 8) as u8,
            TIMA_ADDR => self.timer.tima,
            TMA_ADDR => self.timer.tma,
            TAC_ADDR => self.timer.tac | 0xF8,
            SB_ADDR => self.serial.sb,
            SC_ADDR => self.serial.sc,
            LCDC_ADDR => self.ppu.lcdc,
            SCY_ADDR => self.ppu.scy,
            SCX_ADDR => self.ppu.scx,
            LY_ADDR => self.ppu.ly,
            WY_ADDR => self.ppu.wy,
            WX_ADDR => self.ppu.wx,
            BGP_ADDR => self.ppu.bgp,
            OBP0_ADDR => self.ppu.obp0,
            OBP1_ADDR => self.ppu.obp1,
            LYC_ADDR => self.ppu.lyc,
            STAT_ADDR => self.ppu.read_stat(),
            JOYP_ADDR => self.joypad.read(),
            IO_START..=IO_END => 0xFF, // stubbed until peripherals
            HRAM_START..=HRAM_END => self.hram[(addr - HRAM_START) as usize],
            IE_ADDR => self.ie,
        }
    }

    pub fn write(&mut self, addr: u16, val: u8) {
        #[allow(clippy::match_overlapping_arm)]
        match addr {
            ROM_BANK0_START..=ROM_BANK0_END => {} // ROM is read-only
            ROM_BANKN_START..=ROM_BANKN_END => {} // MBC banking goes here later
            VRAM_START..=VRAM_END => self.ppu.vram[(addr - VRAM_START) as usize] = val,
            EXTRAM_START..=EXTRAM_END => {} // stubbed until MBC
            WRAM_START..=WRAM_END => self.wram[(addr - WRAM_START) as usize] = val,
            ECHO_START..=ECHO_END => self.wram[(addr - ECHO_START) as usize] = val,
            OAM_START..=OAM_END => self.ppu.oam[(addr - OAM_START) as usize] = val,
            FORBIDDEN_START..=FORBIDDEN_END => {} // writes ignored
            DIV_ADDR => self.timer.write_div(),
            TIMA_ADDR => self.timer.write_tima(val),
            TMA_ADDR => self.timer.tma = val,
            TAC_ADDR => self.timer.tac = val & 0x07,
            IF_ADDR => self.if_ = val,
            SB_ADDR => self.serial.sb = val,
            SC_ADDR => {
                if self.serial.write_sc(val) {
                    self.request_interrupt(Interrupt::Serial);
                }
            }
            LCDC_ADDR => self.ppu.lcdc = val,
            STAT_ADDR => {
                if self.ppu.write_stat(val) {
                    self.request_interrupt(Interrupt::LcdStat)
                }
            }
            SCY_ADDR => self.ppu.scy = val,
            SCX_ADDR => self.ppu.scx = val,
            LY_ADDR => {}
            LYC_ADDR => {
                if self.ppu.set_lyc(val) {
                    self.request_interrupt(Interrupt::LcdStat);
                }
            }
            WY_ADDR => self.ppu.wy = val,
            WX_ADDR => self.ppu.wx = val,
            BGP_ADDR => self.ppu.bgp = val,
            OBP0_ADDR => self.ppu.obp0 = val,
            OBP1_ADDR => self.ppu.obp1 = val,
            JOYP_ADDR => self.joypad.write(val),
            IO_START..=IO_END => {} // stubbed until peripherals
            HRAM_START..=HRAM_END => self.hram[(addr - HRAM_START) as usize] = val,
            IE_ADDR => self.ie = val,
        }
    }

    pub fn step_timer(&mut self, cycles: u8) {
        if self.timer.step(cycles) {
            self.request_interrupt(Interrupt::Timer);
        }
    }

    pub fn request_interrupt(&mut self, interrupt: Interrupt) {
        self.if_ |= 1 << interrupt as u8;
    }

    pub fn new(cart: Cartridge) -> Self {
        Self {
            cart,
            wram: [0u8; 0x2000],
            hram: [0u8; 0x7F],
            ie: 0,
            if_: 0,
            timer: Timer::new(),
            serial: Serial::new(),
            ppu: Ppu::new(),
            joypad: Joypad::new(),
        }
    }
}
