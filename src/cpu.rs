use crate::{bus::Bus, cartridge::Cartridge};

pub struct Cpu {
    a: u8,
    f: F,
    b: u8,
    c: u8,
    d: u8,
    e: u8,
    h: u8,
    l: u8,
    sp: u16,
    pc: u16,
    bus: Bus,
}

const Z: u8 = 0x80;
const N: u8 = 0x40;
const H: u8 = 0x20;
const C: u8 = 0x10;

#[derive(Default)]
struct F {
    f: u8,
}

impl F {
    fn z(&self) -> bool {
        self.f & Z != 0
    }

    fn n(&self) -> bool {
        self.f & N != 0
    }

    fn h(&self) -> bool {
        self.f & H != 0
    }

    fn c(&self) -> bool {
        self.f & C != 0
    }

    fn set(&mut self, z: bool, n: bool, h: bool, c: bool) {
        self.f = (z as u8) << 7 | (n as u8) << 6 | (h as u8) << 5 | (c as u8) << 4;
    }

    fn check(&self, cc: u8) -> bool {
        match cc {
            0 => !self.z(),
            1 => self.z(),
            2 => !self.c(),
            3 => self.c(),
            _ => unreachable!(),
        }
    }
}

impl Cpu {
    fn hl(&self) -> u16 {
        (self.h as u16) << 8 | self.l as u16
    }
    fn bc(&self) -> u16 {
        (self.b as u16) << 8 | self.c as u16
    }

    fn de(&self) -> u16 {
        (self.d as u16) << 8 | self.e as u16
    }

    fn alu(&mut self, op: u8, val: u8) {
        match op {
            // ADD
            0 => {
                let result = (self.a as u16) + (val as u16);
                self.f.set(
                    result as u8 == 0,
                    false,
                    (self.a & 0x0F) + (val & 0x0F) > 0x0F,
                    result > 0xFF,
                );
                self.a = result as u8;
            }
            // ADC
            1 => {
                let carry = self.f.c() as u16;
                let result = (self.a as u16) + (val as u16) + carry;
                self.f.set(
                    result as u8 == 0,
                    false,
                    (self.a & 0x0F) + (val & 0x0F) + carry as u8 > 0x0F,
                    result > 0xFF,
                );
                self.a = result as u8;
            }
            // SUB
            2 => {
                let result = (self.a as u16).wrapping_sub(val as u16);
                self.f.set(
                    result as u8 == 0,
                    true,
                    (self.a & 0x0F) < (val & 0x0F),
                    self.a < val,
                );
                self.a = result as u8;
            }
            // SBC
            3 => {
                let carry = self.f.c() as u8;
                let result = (self.a as u16)
                    .wrapping_sub(val as u16)
                    .wrapping_sub(carry as u16);
                self.f.set(
                    result as u8 == 0,
                    true,
                    (self.a & 0x0F) < (val & 0x0F) + carry,
                    result > 0xFF,
                );
                self.a = result as u8;
            }
            // AND
            4 => {
                self.a &= val;
                self.f.set(self.a == 0, false, true, false);
            }
            // XOR
            5 => {
                self.a ^= val;
                self.f.set(self.a == 0, false, false, false);
            }
            // OR
            6 => {
                self.a |= val;
                self.f.set(self.a == 0, false, false, false);
            }
            // CP
            7 => {
                let result = (self.a as u16).wrapping_sub(val as u16);
                self.f.set(
                    result as u8 == 0,
                    true,
                    (self.a & 0x0F) < (val & 0x0F),
                    self.a < val,
                );
            }
            _ => unreachable!(),
        }
    }

    fn fetch_byte(&mut self) -> u8 {
        let byte = self.bus.read(self.pc);
        self.pc += 1;
        byte
    }

    fn fetch_word(&mut self) -> u16 {
        let lo = self.fetch_byte() as u16;
        let hi = self.fetch_byte() as u16;
        (hi << 8) | lo
    }

    fn read_register(&mut self, idx: u8) -> u8 {
        match idx {
            0 => self.b,
            1 => self.c,
            2 => self.d,
            3 => self.e,
            4 => self.h,
            5 => self.l,
            6 => self.bus.read(self.hl()),
            7 => self.a,
            _ => unreachable!(),
        }
    }

    fn write_register(&mut self, idx: u8, val: u8) {
        match idx {
            0 => self.b = val,
            1 => self.c = val,
            2 => self.d = val,
            3 => self.e = val,
            4 => self.h = val,
            5 => self.l = val,
            6 => self.bus.write(self.hl(), val),
            7 => self.a = val,
            _ => unreachable!(),
        }
    }
    pub fn tick(&mut self) -> u8 {
        let opcode = self.fetch_byte();
        match opcode {
            // NOP
            0x00 => 4,

            // LD BC, nn
            0x01 => {
                self.c = self.fetch_byte();
                self.b = self.fetch_byte();
                12
            }
            // LD DE, nn
            0x11 => {
                self.e = self.fetch_byte();
                self.d = self.fetch_byte();
                12
            }
            // LD HL, nn
            0x21 => {
                self.l = self.fetch_byte();
                self.h = self.fetch_byte();
                12
            }
            // LD SP, nn
            0x31 => {
                self.sp = self.fetch_word();
                12
            }

            // LD r, n
            0x06 | 0x0E | 0x16 | 0x1E | 0x26 | 0x2E | 0x3E => {
                let dst = (opcode >> 3) & 0x07;
                let val = self.fetch_byte();
                self.write_register(dst, val);
                8
            }

            // LD r, r / LD r, (HL) / LD (HL), r
            0x40..=0x7F => {
                if opcode == 0x76 {
                    todo!("HALT");
                }
                let dst = (opcode >> 3) & 0x07;
                let src = opcode & 0x07;
                let val = self.read_register(src);
                self.write_register(dst, val);
                if src == 6 || dst == 6 { 8 } else { 4 }
            }
            0xEA => {
                let addr = self.fetch_word();
                self.bus.write(addr, self.a);
                16
            }
            0xFA => {
                let addr = self.fetch_word();
                self.a = self.bus.read(addr);
                16
            }
            // LD BC A
            0x02 => {
                self.bus.write(self.bc(), self.a);
                8
            }
            // LD DE A
            0x12 => {
                self.bus.write(self.de(), self.a);
                8
            }
            0x0A => {
                self.a = self.bus.read(self.bc());
                8
            }
            0x1A => {
                self.a = self.bus.read(self.de());
                8
            }
            0x22 => {
                self.bus.write(self.hl(), self.a);
                8
            }
            // JP nn
            0xC3 => {
                self.pc = self.fetch_word();
                16
            }
            // JP HL
            0xE9 => {
                self.pc = self.hl();
                4
            }
            // JP NZ, nn / JP Z, nn / JP NC, nn / JP C, nn
            0xC2 | 0xCA | 0xD2 | 0xDA => {
                let target = self.fetch_word();
                if self.f.check((opcode >> 3) & 0x03) {
                    self.pc = target;
                    16
                } else {
                    12
                }
            }

            // JR e
            0x18 => {
                let offset = self.fetch_byte() as i8;
                self.pc = self.pc.wrapping_add_signed(offset as i16);
                12
            }
            // JR NZ, e / JR Z, e / JR NC, e / JR C, e
            0x20 | 0x28 | 0x30 | 0x38 => {
                let offset = self.fetch_byte() as i8;
                if self.f.check((opcode >> 3) & 0x03) {
                    self.pc = self.pc.wrapping_add_signed(offset as i16);
                    12
                } else {
                    8
                }
            }
            // ADD A, r / ADC A, r / SUB A, r / SBC A, r / AND A, r / XOR A, r / OR A, r / CP A, r
            0x80..=0xBF => {
                let val = self.read_register(opcode & 0x07);
                self.alu((opcode >> 3) & 0x07, val);
                if opcode & 0x07 == 6 { 8 } else { 4 }
            }
            // ADD A, n / ADC A, n / SUB A, n / SBC A, n / AND A, n / XOR A, n / OR A, n / CP A, n
            0xC6 | 0xCE | 0xD6 | 0xDE | 0xE6 | 0xEE | 0xF6 | 0xFE => {
                let val = self.fetch_byte();
                self.alu((opcode >> 3) & 0x07, val);
                8
            }

            _ => todo!("opcode {:#04X}", opcode),
        }
    }

    pub fn new(cart: Cartridge) -> Self {
        let bus = Bus::new(cart);
        Cpu {
            bus,
            a: 0,
            f: F::default(),
            b: 0,
            c: 0,
            d: 0,
            e: 0,
            h: 0,
            l: 0,
            sp: 0,
            // after the boot ROM enter at 0x0100
            pc: 0x0100,
        }
    }
}
