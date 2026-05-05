use crate::bus::{Bus, IE_ADDR, IF_ADDR, IO_START};

#[derive(Default)]
struct F {
    f: u8,
}

impl F {
    fn z(&self) -> bool {
        self.f & 0x80 != 0
    }
    fn n(&self) -> bool {
        self.f & 0x40 != 0
    }
    fn h(&self) -> bool {
        self.f & 0x20 != 0
    }
    fn c(&self) -> bool {
        self.f & 0x10 != 0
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

#[derive(Default)]
struct Registers {
    a: u8,
    f: F,
    b: u8,
    c: u8,
    d: u8,
    e: u8,
    h: u8,
    l: u8,
}

impl Registers {
    fn af(&self) -> u16 {
        (self.a as u16) << 8 | self.f.f as u16
    }

    fn hl(&self) -> u16 {
        (self.h as u16) << 8 | self.l as u16
    }
    fn bc(&self) -> u16 {
        (self.b as u16) << 8 | self.c as u16
    }
    fn de(&self) -> u16 {
        (self.d as u16) << 8 | self.e as u16
    }
    fn set_af(&mut self, val: u16) {
        self.a = (val >> 8) as u8;
        self.f.f = val as u8 & 0xF0; // mask low nibble
    }

    fn set_hl(&mut self, val: u16) {
        self.h = (val >> 8) as u8;
        self.l = val as u8;
    }
    fn set_bc(&mut self, val: u16) {
        self.b = (val >> 8) as u8;
        self.c = val as u8;
    }
    fn set_de(&mut self, val: u16) {
        self.d = (val >> 8) as u8;
        self.e = val as u8;
    }

    fn read(&self, idx: u8, bus: &Bus) -> u8 {
        match idx {
            0 => self.b,
            1 => self.c,
            2 => self.d,
            3 => self.e,
            4 => self.h,
            5 => self.l,
            6 => bus.read(self.hl()),
            7 => self.a,
            _ => unreachable!(),
        }
    }

    fn write(&mut self, idx: u8, val: u8, bus: &mut Bus) {
        match idx {
            0 => self.b = val,
            1 => self.c = val,
            2 => self.d = val,
            3 => self.e = val,
            4 => self.h = val,
            5 => self.l = val,
            6 => bus.write(self.hl(), val),
            7 => self.a = val,
            _ => unreachable!(),
        }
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
}

pub struct Cpu {
    regs: Registers,
    sp: u16,
    pub pc: u16,
    pub ime: bool,
    ime_pending: bool,
    pub halted: bool,
    // HALT bug: when HALT is executed with IME=0 and a pending interrupt, PC fails to increment on the next fetch
    halt_bug: bool,
}

impl Cpu {
    fn fetch_byte(&mut self, bus: &Bus) -> u8 {
        let byte = bus.read(self.pc);
        if self.halt_bug {
            self.halt_bug = false;
        } else {
            self.pc += 1;
        }
        byte
    }

    fn fetch_word(&mut self, bus: &Bus) -> u16 {
        let lo = self.fetch_byte(bus) as u16;
        let hi = self.fetch_byte(bus) as u16;
        (hi << 8) | lo
    }

    fn call(&mut self, target: u16, bus: &mut Bus) {
        self.push(self.pc, bus);
        self.pc = target;
    }

    fn push(&mut self, value: u16, bus: &mut Bus) {
        self.sp = self.sp.wrapping_sub(1);
        bus.write(self.sp, (value >> 8) as u8);
        self.sp = self.sp.wrapping_sub(1);
        bus.write(self.sp, value as u8);
    }

    fn pop(&mut self, bus: &Bus) -> u16 {
        let lo = bus.read(self.sp) as u16;
        self.sp = self.sp.wrapping_add(1);
        let hi = bus.read(self.sp) as u16;
        self.sp = self.sp.wrapping_add(1);
        (hi << 8) | lo
    }

    pub fn tick(&mut self, bus: &mut Bus) -> u8 {
        // Determine interrupts. IF bits 5-7 always read as 1 (handled in bus),
        // but only bits 0-4 have valid vectors; mask to 0x1F for dispatch.
        let pending = bus.read(IE_ADDR) & bus.read(IF_ADDR);
        let dispatchable = pending & 0x1F;
        if dispatchable != 0 && self.ime {
            self.halted = false;
            self.ime = false;
            let bit = dispatchable.trailing_zeros() as u8;
            bus.write(IF_ADDR, bus.read(IF_ADDR) & !(1 << bit)); // acknowledge
            self.push(self.pc, bus);
            self.pc = 0x40 + (bit as u16 * 8); // jump to vector
            return 20;
        }
        if self.ime_pending {
            self.ime = true;
            self.ime_pending = false
        }

        if self.halted {
            if pending != 0 {
                self.halted = false;
            }
            return 4;
        }
        let opcode = self.fetch_byte(bus);
        match opcode {
            // NOP
            0x00 => 4,

            // RLCA
            0x07 => {
                let c = self.regs.a & 0x80 != 0;
                self.regs.a = (self.regs.a << 1) | c as u8;
                self.regs.f.set(false, false, false, c);
                4
            }
            // RRCA
            0x0F => {
                let c = self.regs.a & 0x01 != 0;
                self.regs.a = (self.regs.a >> 1) | ((c as u8) << 7);
                self.regs.f.set(false, false, false, c);
                4
            }
            // RLA
            0x17 => {
                let c = self.regs.a & 0x80 != 0;
                self.regs.a = (self.regs.a << 1) | self.regs.f.c() as u8;
                self.regs.f.set(false, false, false, c);
                4
            }
            // RRA
            0x1F => {
                let c = self.regs.a & 0x01 != 0;
                self.regs.a = (self.regs.a >> 1) | ((self.regs.f.c() as u8) << 7);
                self.regs.f.set(false, false, false, c);
                4
            }

            // LD BC, nn
            0x01 => {
                self.regs.c = self.fetch_byte(bus);
                self.regs.b = self.fetch_byte(bus);
                12
            }
            // STOP
            0x10 => {
                self.fetch_byte(bus);
                4
            }
            // LD DE, nn
            0x11 => {
                self.regs.e = self.fetch_byte(bus);
                self.regs.d = self.fetch_byte(bus);
                12
            }
            // LD HL, nn
            0x21 => {
                self.regs.l = self.fetch_byte(bus);
                self.regs.h = self.fetch_byte(bus);
                12
            }
            // LD SP, nn
            0x31 => {
                self.sp = self.fetch_word(bus);
                12
            }

            // LD r, n
            0x06 | 0x0E | 0x16 | 0x1E | 0x26 | 0x2E | 0x3E => {
                let dst = (opcode >> 3) & 0x07;
                let val = self.fetch_byte(bus);
                self.regs.write(dst, val, bus);
                8
            }

            // LD r, r / LD r, (HL) / LD (HL), r
            0x40..=0x7F => {
                // HALT
                if opcode == 0x76 {
                    let pending = bus.read(IE_ADDR) & bus.read(IF_ADDR);
                    if !self.ime && pending != 0 {
                        self.halt_bug = true;
                    } else {
                        self.halted = true;
                    }
                    return 4;
                }
                let dst = (opcode >> 3) & 0x07;
                let src = opcode & 0x07;
                let val = self.regs.read(src, bus);
                self.regs.write(dst, val, bus);
                if src == 6 || dst == 6 { 8 } else { 4 }
            }

            // LD (nn), A
            0xEA => {
                let addr = self.fetch_word(bus);
                bus.write(addr, self.regs.a);
                16
            }
            // LD A, (nn)
            0xFA => {
                let addr = self.fetch_word(bus);
                self.regs.a = bus.read(addr);
                16
            }
            // LD (BC), A
            0x02 => {
                bus.write(self.regs.bc(), self.regs.a);
                8
            }
            // LD (DE), A
            0x12 => {
                bus.write(self.regs.de(), self.regs.a);
                8
            }
            // LD A, (BC)
            0x0A => {
                self.regs.a = bus.read(self.regs.bc());
                8
            }
            // LD A, (DE)
            0x1A => {
                self.regs.a = bus.read(self.regs.de());
                8
            }
            // LD (HL+), A
            0x22 => {
                bus.write(self.regs.hl(), self.regs.a);
                self.regs.set_hl(self.regs.hl().wrapping_add(1));
                8
            }
            // LD (HL-), A
            0x32 => {
                bus.write(self.regs.hl(), self.regs.a);
                self.regs.set_hl(self.regs.hl().wrapping_sub(1));
                8
            }
            // LD A, (HL+)
            0x2A => {
                self.regs.a = bus.read(self.regs.hl());
                self.regs.set_hl(self.regs.hl().wrapping_add(1));
                8
            }
            // DAA
            0x27 => {
                let mut a = self.regs.a as u16;
                let mut c = self.regs.f.c();
                if !self.regs.f.n() {
                    if self.regs.f.h() || (a & 0x0F) > 9 {
                        a = a.wrapping_add(0x06);
                    }
                    if c || a > 0x9F {
                        a = a.wrapping_add(0x60);
                        c = true;
                    }
                } else {
                    if self.regs.f.h() {
                        a = a.wrapping_sub(0x06);
                    }
                    if c {
                        a = a.wrapping_sub(0x60);
                    }
                }
                self.regs.a = a as u8;
                self.regs.f.set(self.regs.a == 0, self.regs.f.n(), false, c);
                4
            }
            // CPL
            0x2F => {
                self.regs.a ^= 0xFF;
                self.regs
                    .f
                    .set(self.regs.f.z(), true, true, self.regs.f.c());
                4
            }
            // LD A, (HL-)
            0x3A => {
                self.regs.a = bus.read(self.regs.hl());
                self.regs.set_hl(self.regs.hl().wrapping_sub(1));
                8
            }
            // SCF
            0x37 => {
                self.regs.f.set(self.regs.f.z(), false, false, true);
                4
            }
            // CCF
            0x3F => {
                self.regs
                    .f
                    .set(self.regs.f.z(), false, false, !self.regs.f.c());
                4
            }

            // LD (FF00+n), A
            0xE0 => {
                bus.write(IO_START + self.fetch_byte(bus) as u16, self.regs.a);
                12
            }
            // LD A, (FF00+n)
            0xF0 => {
                self.regs.a = bus.read(IO_START + self.fetch_byte(bus) as u16);
                12
            }
            // LD (FF00+C), A
            0xE2 => {
                bus.write(IO_START + self.regs.c as u16, self.regs.a);
                8
            }
            // LD A, (FF00+C)
            0xF2 => {
                self.regs.a = bus.read(IO_START + self.regs.c as u16);
                8
            }

            // LD (HL), n
            0x36 => {
                bus.write(self.regs.hl(), self.fetch_byte(bus));
                12
            }
            // LD (nn), SP
            0x08 => {
                let addr = self.fetch_word(bus);
                bus.write(addr, self.sp as u8);
                bus.write(addr + 1, (self.sp >> 8) as u8);
                20
            }
            // LD SP, HL
            0xF9 => {
                self.sp = self.regs.hl();
                8
            }
            // ADD SP, e
            0xE8 => {
                let e = self.fetch_byte(bus) as i8;
                let result = (self.sp as i32) + (e as i32);
                self.regs.f.set(
                    false,
                    false,
                    (self.sp ^ e as i16 as u16 ^ result as u16) & 0x10 != 0,
                    (self.sp ^ e as i16 as u16 ^ result as u16) & 0x100 != 0,
                );
                self.sp = result as u16;
                16
            }
            0xC7 | 0xCF | 0xD7 | 0xDF | 0xE7 | 0xEF | 0xF7 | 0xFF => {
                self.call((opcode & 0x38) as u16, bus);
                16
            }
            // LD HL, SP+e
            0xF8 => {
                let e = self.fetch_byte(bus) as i8;
                let result = (self.sp as i32) + (e as i32);
                self.regs.set_hl(result as u16);
                self.regs.f.set(
                    false,
                    false,
                    (self.sp ^ e as i16 as u16 ^ result as u16) & 0x10 != 0,
                    (self.sp ^ e as i16 as u16 ^ result as u16) & 0x100 != 0,
                );
                12
            }
            // JP nn
            0xC3 => {
                self.pc = self.fetch_word(bus);
                16
            }
            // JP HL
            0xE9 => {
                self.pc = self.regs.hl();
                4
            }
            // JP NZ, nn / JP Z, nn / JP NC, nn / JP C, nn
            0xC2 | 0xCA | 0xD2 | 0xDA => {
                let target = self.fetch_word(bus);
                if self.regs.f.check((opcode >> 3) & 0x03) {
                    self.pc = target;
                    16
                } else {
                    12
                }
            }

            // DI
            0xF3 => {
                self.ime = false;
                4
            }
            // EI
            0xFB => {
                self.ime_pending = true;
                4
            }

            // PUSH bc
            0xC5 => {
                self.push(self.regs.bc(), bus);
                16
            }
            // PUSH de
            0xD5 => {
                self.push(self.regs.de(), bus);
                16
            }
            // PUSH hl
            0xE5 => {
                self.push(self.regs.hl(), bus);
                16
            }
            // PUSH af
            0xF5 => {
                self.push(self.regs.af(), bus);
                16
            }
            // POP bc
            0xC1 => {
                let val = self.pop(bus);
                self.regs.set_bc(val);
                12
            }
            // POP de
            0xD1 => {
                let val = self.pop(bus);
                self.regs.set_de(val);
                12
            }
            // POP hl
            0xE1 => {
                let val = self.pop(bus);
                self.regs.set_hl(val);
                12
            }
            // POP af
            0xF1 => {
                let val = self.pop(bus);
                self.regs.set_af(val);
                12
            }
            // Call nn
            0xCD => {
                let addr = self.fetch_word(bus);
                self.call(addr, bus);
                24
            }
            // CALL cc, nn
            0xC4 | 0xCC | 0xD4 | 0xDC => {
                let target = self.fetch_word(bus);
                if self.regs.f.check((opcode >> 3) & 0x03) {
                    self.call(target, bus);
                    24
                } else {
                    12
                }
            }
            // RET
            0xC9 => {
                self.pc = self.pop(bus);
                16
            }
            // RETI
            0xD9 => {
                self.pc = self.pop(bus);
                self.ime = true;
                16
            }
            // RET cc
            0xC0 | 0xC8 | 0xD0 | 0xD8 => {
                if self.regs.f.check((opcode >> 3) & 0x03) {
                    self.pc = self.pop(bus);
                    20
                } else {
                    8
                }
            }

            // JR e
            0x18 => {
                let offset = self.fetch_byte(bus) as i8;
                self.pc = self.pc.wrapping_add_signed(offset as i16);
                12
            }
            // JR NZ, e / JR Z, e / JR NC, e / JR C, e
            0x20 | 0x28 | 0x30 | 0x38 => {
                let offset = self.fetch_byte(bus) as i8;
                if self.regs.f.check((opcode >> 3) & 0x03) {
                    self.pc = self.pc.wrapping_add_signed(offset as i16);
                    12
                } else {
                    8
                }
            }

            // ADD A, r / ADC A, r / SUB A, r / SBC A, r / AND A, r / XOR A, r / OR A, r / CP A, r
            0x80..=0xBF => {
                let val = self.regs.read(opcode & 0x07, bus);
                self.regs.alu((opcode >> 3) & 0x07, val);
                if opcode & 0x07 == 6 { 8 } else { 4 }
            }
            // ADD A, n / ADC A, n / SUB A, n / SBC A, n / AND A, n / XOR A, n / OR A, n / CP A, n
            0xC6 | 0xCE | 0xD6 | 0xDE | 0xE6 | 0xEE | 0xF6 | 0xFE => {
                let val = self.fetch_byte(bus);
                self.regs.alu((opcode >> 3) & 0x07, val);
                8
            }
            // INCR n
            0x04 | 0x0C | 0x14 | 0x1C | 0x24 | 0x2c | 0x34 | 0x3C => {
                let c = self.regs.f.c();
                let idx = (opcode >> 3) & 0x07;
                let v = self.regs.read(idx, bus);
                let result = v.wrapping_add(1);
                self.regs.write(idx, result, bus);
                self.regs.f.set(result == 0, false, v & 0x0F == 0x0F, c);
                if idx == 6 { 12 } else { 4 }
            }

            // DEC n
            0x05 | 0x0D | 0x15 | 0x1D | 0x25 | 0x2d | 0x35 | 0x3D => {
                let c = self.regs.f.c();
                let idx = (opcode >> 3) & 0x07;
                let v = self.regs.read(idx, bus);
                let result = v.wrapping_sub(1);
                self.regs.write(idx, result, bus);
                self.regs.f.set(result == 0, true, v & 0x0F == 0x00, c);
                if idx == 6 { 12 } else { 4 }
            }
            // INC rr
            0x03 | 0x13 | 0x23 | 0x33 => {
                match (opcode >> 4) & 0x03 {
                    0 => self.regs.set_bc(self.regs.bc().wrapping_add(1)),
                    1 => self.regs.set_de(self.regs.de().wrapping_add(1)),
                    2 => self.regs.set_hl(self.regs.hl().wrapping_add(1)),
                    3 => self.sp = self.sp.wrapping_add(1),
                    _ => unreachable!(),
                };
                8
            }
            // INC rr
            0x0B | 0x1B | 0x2B | 0x3B => {
                match (opcode >> 4) & 0x03 {
                    0 => self.regs.set_bc(self.regs.bc().wrapping_sub(1)),
                    1 => self.regs.set_de(self.regs.de().wrapping_sub(1)),
                    2 => self.regs.set_hl(self.regs.hl().wrapping_sub(1)),
                    3 => self.sp = self.sp.wrapping_sub(1),
                    _ => unreachable!(),
                };
                8
            }
            // ADD HL, rr
            0x09 | 0x19 | 0x29 | 0x39 => {
                let rr = match (opcode >> 4) & 0x03 {
                    0 => self.regs.bc(),
                    1 => self.regs.de(),
                    2 => self.regs.hl(),
                    3 => self.sp,
                    _ => unreachable!(),
                };
                let result = (self.regs.hl() as u32) + (rr as u32);
                self.regs.f.set(
                    self.regs.f.z(),
                    false,
                    (self.regs.hl() & 0x0FFF) + (rr & 0x0FFF) > 0x0FFF,
                    result > 0xFFFF,
                );
                self.regs.set_hl(result as u16);
                8
            }
            // CB
            0xCB => {
                let cb_op = self.fetch_byte(bus);
                let idx = cb_op & 0x07;
                let val = self.regs.read(idx, bus);
                let bit = (cb_op >> 3) & 0x07;
                match cb_op {
                    // CB BIT
                    0x40..=0x7F => {
                        self.regs
                            .f
                            .set(val & (1 << bit) == 0, false, true, self.regs.f.c());
                        if idx == 6 { 12 } else { 8 }
                    }
                    // CB RES
                    0x80..=0xBF => {
                        self.regs.write(idx, val & !(1 << bit), bus);
                        if idx == 6 { 16 } else { 8 }
                    }
                    // CB SET
                    0xC0..=0xFF => {
                        self.regs.write(idx, val | (1 << bit), bus);
                        if idx == 6 { 16 } else { 8 }
                    }
                    0x00..=0x3F => {
                        let (r, c) = match bit {
                            // RLC
                            0 => {
                                let c = val & 0x80 != 0;
                                ((val << 1) | c as u8, c)
                            }
                            // RRC
                            1 => {
                                let c = val & 0x01 != 0;
                                ((val >> 1) | ((c as u8) << 7), c)
                            }
                            // RL
                            2 => {
                                let c = val & 0x80 != 0;
                                ((val << 1) | self.regs.f.c() as u8, c)
                            }
                            // RR
                            3 => {
                                let c = val & 0x01 != 0;
                                ((val >> 1) | ((self.regs.f.c() as u8) << 7), c)
                            }
                            // SLA
                            4 => {
                                let c = val & 0x80 != 0;
                                (val << 1, c)
                            }
                            // SRA
                            5 => {
                                let c = val & 0x01 != 0;
                                ((val >> 1) | (val & 0x80), c)
                            }
                            // SWAP
                            6 => (val.rotate_right(4), false),
                            // SRL
                            7 => {
                                let c = val & 0x01 != 0;
                                (val >> 1, c)
                            }
                            _ => unreachable!(),
                        };
                        self.regs.write(idx, r, bus);
                        self.regs.f.set(r == 0, false, false, c);
                        if idx == 6 { 16 } else { 8 }
                    }
                }
            }
            _ => todo!("opcode {:#04X}", opcode),
        }
    }

    pub fn new() -> Self {
        Cpu {
            regs: Registers {
                a: 0x01,
                f: F { f: 0xB0 },
                b: 0x00,
                c: 0x13,
                d: 0x00,
                e: 0xD8,
                h: 0x01,
                l: 0x4D,
            },
            sp: 0xFFFE,
            ime_pending: false,
            // after the boot ROM, enter at 0x0100
            pc: 0x0100,
            ime: false,
            halted: false,
            halt_bug: false,
        }
    }
}
