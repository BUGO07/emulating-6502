macro_rules! bit {
    ($x:expr) => {
        1 << $x
    };
}

bitflags::bitflags! {
    #[derive(Default, Clone, Copy)]
    struct Status: u8 {
        // set by arithmetic op
        const NEGATIVE = bit!(7);
        // set by arithmetic op
        const OVERFLOW = bit!(6);
        const UNUSED = bit!(5);
        // set by brk instruction
        const BREAK = bit!(4);
        // set when performing math in BCD
        const DECIMAL = bit!(3);
        const INTERRUPT_DISABLE = bit!(2);
        // set by arithmetic op
        const ZERO = bit!(1);
        // set by arithmetic op
        const CARRY = bit!(0);
    }
}

struct Cpu {
    a: u8,
    x: u8,
    y: u8,
    pc: u16,
    sp: u8,
    p: Status,
    memory: [u8; 0x10000],
}

impl Cpu {
    fn new() -> Self {
        Self {
            a: 0x00,
            x: 0x00,
            y: 0x00,
            sp: 0xFD,
            pc: 0x0000,
            p: Status::INTERRUPT_DISABLE | Status::UNUSED,
            memory: [0x00u8; 0x10000],
        }
    }

    fn read(&self, addr: u16) -> u8 {
        self.memory[addr as usize]
    }

    fn write(&mut self, addr: u16, value: u8) {
        self.memory[addr as usize] = value;
    }

    fn read_u16(&self, addr: u16) -> u16 {
        (self.read(addr) as u16) | ((self.read(addr.wrapping_add(1)) as u16) << 8)
    }

    fn reset(&mut self) {
        self.pc = self.read_u16(0xFFFC); // reset vector
        self.sp = 0xFD;
        self.p = Status::INTERRUPT_DISABLE | Status::UNUSED;
    }

    fn fetch(&mut self) -> u8 {
        let x = self.read(self.pc);
        self.pc = self.pc.wrapping_add(1);
        x
    }

    fn set_zn(&mut self, x: u8) {
        if x == 0 {
            self.p |= Status::ZERO;
        } else {
            self.p &= !Status::ZERO;
        }
        if x & 0x80 != 0 {
            self.p |= Status::NEGATIVE;
        } else {
            self.p &= !Status::NEGATIVE;
        }
    }

    fn addr_immediate(&mut self) -> u16 {
        let addr = self.pc;
        self.pc = self.pc.wrapping_add(1);
        addr
    }

    fn addr_absolute(&mut self) -> u16 {
        (self.fetch() as u16) | ((self.fetch() as u16) << 8)
    }

    fn addr_zero_page(&mut self) -> u16 {
        self.fetch() as u16
    }

    fn addr_zero_page_x(&mut self) -> u16 {
        self.fetch().wrapping_add(self.x) as u16
    }

    fn addr_zero_page_y(&mut self) -> u16 {
        self.fetch().wrapping_add(self.y) as u16
    }

    fn addr_absolute_x(&mut self) -> u16 {
        self.addr_absolute().wrapping_add(self.x as u16)
    }

    fn addr_absolute_y(&mut self) -> u16 {
        self.addr_absolute().wrapping_add(self.y as u16)
    }

    fn addr_indirect_x(&mut self) -> u16 {
        let zp = self.fetch().wrapping_add(self.x);
        (self.read(zp as u16) as u16) | ((self.read(zp.wrapping_add(1) as u16) as u16) << 8)
    }

    fn addr_indirect_y(&mut self) -> u16 {
        let zp = self.fetch();
        ((self.read(zp as u16) as u16) | ((self.read(zp.wrapping_add(1) as u16) as u16) << 8))
            .wrapping_add(self.y as u16)
    }

    fn addr_indirect(&mut self) -> u16 {
        // jmp hardware bug
        let ptr = self.addr_absolute();
        let lo = self.read(ptr);
        let hi_addr = if ptr & 0x00FF == 0x00FF {
            ptr & 0xFF00
        } else {
            ptr.wrapping_add(1)
        };
        let hi = self.read(hi_addr);
        (lo as u16) | ((hi as u16) << 8)
    }

    fn addr_relative(&mut self) -> u16 {
        let offset = self.fetch() as i8;
        self.pc.wrapping_add(offset as u16)
    }

    fn step(&mut self) {
        let op = self.fetch();
        // decode and execute
        // impl - no operand
        // imm - the exact byte is the opperand
        // zp - 1 byte zero page address
        // abs - full 2 byte address
        // rel - signed byte relative to PC
        match op {
            // BRK  impl    1/7
            0x00 => {}
            // ORA  (zp,X)  2/6
            0x01 => {}
            // ORA  zp      2/3
            0x05 => {}
            // ASL  zp      2/5
            0x06 => {}
            // PHP  impl    1/3
            0x08 => {}
            // ORA  imm     2/2
            0x09 => {}
            // ASL  acc     1/2
            0x0A => {}
            // ORA  abs     3/4
            0x0D => {}
            // ASL  abs     3/6
            0x0E => {}
            // BPL  rel     2/2*
            0x10 => {}
            // ORA  (zp),Y  2/5+
            0x11 => {}
            // ORA  zp,X    2/4
            0x15 => {}
            // ASL  zp,X    2/6
            0x16 => {}
            // CLC  impl    1/2
            0x18 => {}
            // ORA  abs,Y   3/4+
            0x19 => {}
            // ORA  abs,X   3/4+
            0x1D => {}
            // ASL  abs,X   3/7
            0x1E => {}
            // JSR  abs     3/6
            0x20 => {}
            // AND  (zp,X)  2/6
            0x21 => {}
            // BIT  zp      2/3
            0x24 => {}
            // AND  zp      2/3
            0x25 => {}
            // ROL  zp      2/5
            0x26 => {}
            // PLP  impl    1/4
            0x28 => {}
            // AND  imm     2/2
            0x29 => {}
            // ROL  acc     1/2
            0x2A => {}
            // BIT  abs     3/4
            0x2C => {}
            // AND  abs     3/4
            0x2D => {}
            // ROL  abs     3/6
            0x2E => {}
            // BMI  rel     2/2*
            0x30 => {}
            // AND  (zp),Y  2/5+
            0x31 => {}
            // AND  zp,X    2/4
            0x35 => {}
            // ROL  zp,X    2/6
            0x36 => {}
            // SEC  impl    1/2
            0x38 => {}
            // AND  abs,Y   3/4+
            0x39 => {}
            // AND  abs,X   3/4+
            0x3D => {}
            // ROL  abs,X   3/7
            0x3E => {}
            // RTI  impl    1/6
            0x40 => {}
            // EOR  (zp,X)  2/6
            0x41 => {}
            // EOR  zp      2/3
            0x45 => {}
            // LSR  zp      2/5
            0x46 => {}
            // PHA  impl    1/3
            0x48 => {}
            // EOR  imm     2/2
            0x49 => {}
            // LSR  acc     1/2
            0x4A => {}
            // JMP  abs     3/3
            0x4C => {}
            // EOR  abs     3/4
            0x4D => {}
            // LSR  abs     3/6
            0x4E => {}
            // BVC  rel     2/2*
            0x50 => {}
            // EOR  (zp),Y  2/5+
            0x51 => {}
            // EOR  zp,X    2/4
            0x55 => {}
            // LSR  zp,X    2/6
            0x56 => {}
            // CLI  impl    1/2
            0x58 => {}
            // EOR  abs,Y   3/4+
            0x59 => {}
            // EOR  abs,X   3/4+
            0x5D => {}
            // LSR  abs,X   3/7
            0x5E => {}
            // RTS  impl    1/6
            0x60 => {}
            // ADC  (zp,X)  2/6
            0x61 => {}
            // ADC  zp      2/3
            0x65 => {}
            // ROR  zp      2/5
            0x66 => {}
            // PLA  impl    1/4
            0x68 => {}
            // ADC  imm     2/2
            0x69 => {}
            // ROR  acc     1/2
            0x6A => {}
            // JMP  ind     3/5
            0x6C => {}
            // ADC  abs     3/4
            0x6D => {}
            // ROR  abs     3/6
            0x6E => {}
            // BVS  rel     2/2*
            0x70 => {}
            // ADC  (zp),Y  2/5+
            0x71 => {}
            // ADC  zp,X    2/4
            0x75 => {}
            // ROR  zp,X    2/6
            0x76 => {}
            // SEI  impl    1/2
            0x78 => {}
            // ADC  abs,Y   3/4+
            0x79 => {}
            // ADC  abs,X   3/4+
            0x7D => {}
            // ROR  abs,X   3/7
            0x7E => {}
            // STA  (zp,X)  2/6
            0x81 => {
                let addr = self.addr_indirect_x();
                self.write(addr, self.a);
            }
            // STY  zp      2/3
            0x84 => {
                let addr = self.addr_zero_page();
                self.write(addr, self.y);
            }
            // STA  zp      2/3
            0x85 => {
                let addr = self.addr_zero_page();
                self.write(addr, self.a);
            }
            // STX  zp      2/3
            0x86 => {
                let addr = self.addr_zero_page();
                self.write(addr, self.x);
            }
            // DEY  impl    1/2
            0x88 => {}
            // TXA  impl    1/2
            0x8A => {}
            // STY  abs     3/4
            0x8C => {
                let addr = self.addr_absolute();
                self.write(addr, self.y);
            }
            // STA  abs     3/4
            0x8D => {
                let addr = self.addr_absolute();
                self.write(addr, self.a);
            }
            // STX  abs     3/4
            0x8E => {
                let addr = self.addr_absolute();
                self.write(addr, self.x);
            }
            // BCC  rel     2/2*
            0x90 => {}
            // STA  (zp),Y  2/6
            0x91 => {
                let addr = self.addr_indirect_y();
                self.write(addr, self.a);
            }
            // STY  zp,X    2/4
            0x94 => {
                let addr = self.addr_zero_page_x();
                self.write(addr, self.y);
            }
            // STA  zp,X    2/4
            0x95 => {
                let addr = self.addr_zero_page_x();
                self.write(addr, self.a);
            }
            // STX  zp,Y    2/4
            0x96 => {
                let addr = self.addr_zero_page_y();
                self.write(addr, self.x);
            }
            // TYA  impl    1/2
            0x98 => {}
            // STA  abs,Y   3/5
            0x99 => {
                let addr = self.addr_absolute_y();
                self.write(addr, self.a);
            }
            // TXS  impl    1/2
            0x9A => {}
            // STA  abs,X   3/5
            0x9D => {
                let addr = self.addr_absolute_x();
                self.write(addr, self.a);
            }
            // LDY  imm     2/2
            0xA0 => {
                let addr = self.addr_immediate();
                self.y = self.read(addr);
                self.set_zn(self.y);
            }
            // LDA  (zp,X)  2/6
            0xA1 => {
                let addr = self.addr_indirect_x();
                self.a = self.read(addr);
                self.set_zn(self.a);
            }
            // LDX  imm     2/2
            0xA2 => {
                let addr = self.addr_immediate();
                self.x = self.read(addr);
                self.set_zn(self.x);
            }
            // LDY  zp      2/3
            0xA4 => {
                let addr = self.addr_zero_page();
                self.y = self.read(addr);
                self.set_zn(self.y);
            }
            // LDA  zp      2/3
            0xA5 => {
                let addr = self.addr_zero_page();
                self.a = self.read(addr);
                self.set_zn(self.a);
            }
            // LDX  zp      2/3
            0xA6 => {
                let addr = self.addr_zero_page();
                self.x = self.read(addr);
                self.set_zn(self.x);
            }
            // TAY  impl    1/2
            0xA8 => {}
            // LDA  imm     2/2
            0xA9 => {
                let addr = self.addr_immediate();
                self.a = self.read(addr);
                self.set_zn(self.a);
            }
            // TAX  impl    1/2
            0xAA => {}
            // LDY  abs     3/4
            0xAC => {
                let addr = self.addr_absolute();
                self.y = self.read(addr);
                self.set_zn(self.y);
            }
            // LDA  abs     3/4
            0xAD => {
                let addr = self.addr_absolute();
                self.a = self.read(addr);
                self.set_zn(self.a);
            }
            // LDX  abs     3/4
            0xAE => {
                let addr = self.addr_absolute();
                self.x = self.read(addr);
                self.set_zn(self.x);
            }
            // BCS  rel     2/2*
            0xB0 => {}
            // LDA  (zp),Y  2/5+
            0xB1 => {
                let addr = self.addr_indirect_y();
                self.a = self.read(addr);
                self.set_zn(self.a);
            }
            // LDY  zp,X    2/4
            0xB4 => {
                let addr = self.addr_zero_page_x();
                self.y = self.read(addr);
                self.set_zn(self.y);
            }
            // LDA  zp,X    2/4
            0xB5 => {
                let addr = self.addr_zero_page_x();
                self.a = self.read(addr);
                self.set_zn(self.a);
            }
            // LDX  zp,Y    2/4
            0xB6 => {
                let addr = self.addr_zero_page_y();
                self.x = self.read(addr);
                self.set_zn(self.x);
            }
            // CLV  impl    1/2
            0xB8 => {}
            // LDA  abs,Y   3/4+
            0xB9 => {
                let addr = self.addr_absolute_y();
                self.a = self.read(addr);
                self.set_zn(self.a);
            }
            // TSX  impl    1/2
            0xBA => {}
            // LDY  abs,X   3/4+
            0xBC => {
                let addr = self.addr_absolute_x();
                self.y = self.read(addr);
                self.set_zn(self.y);
            }
            // LDA  abs,X   3/4+
            0xBD => {
                let addr = self.addr_absolute_x();
                self.a = self.read(addr);
                self.set_zn(self.a);
            }
            // LDX  abs,Y   3/4+
            0xBE => {
                let addr = self.addr_absolute_y();
                self.x = self.read(addr);
                self.set_zn(self.x);
            }
            // CPY  imm     2/2
            0xC0 => {}
            // CMP  (zp,X)  2/6
            0xC1 => {}
            // CPY  zp      2/3
            0xC4 => {}
            // CMP  zp      2/3
            0xC5 => {}
            // DEC  zp      2/5
            0xC6 => {
                let addr = self.addr_zero_page();
                let val = self.read(addr).wrapping_sub(1);
                self.write(addr, val);
                self.set_zn(val);
            }
            // INY  impl    1/2
            0xC8 => {}
            // CMP  imm     2/2
            0xC9 => {}
            // DEX  impl    1/2
            0xCA => {}
            // CPY  abs     3/4
            0xCC => {}
            // CMP  abs     3/4
            0xCD => {}
            // DEC  abs     3/6
            0xCE => {
                let addr = self.addr_absolute();
                let val = self.read(addr).wrapping_sub(1);
                self.write(addr, val);
                self.set_zn(val);
            }
            // BNE  rel     2/2*
            0xD0 => {}
            // CMP  (zp),Y  2/5+
            0xD1 => {}
            // CMP  zp,X    2/4
            0xD5 => {}
            // DEC  zp,X    2/6
            0xD6 => {
                let addr = self.addr_zero_page_x();
                let val = self.read(addr).wrapping_sub(1);
                self.write(addr, val);
                self.set_zn(val);
            }
            // CLD  impl    1/2
            0xD8 => {}
            // CMP  abs,Y   3/4+
            0xD9 => {}
            // CMP  abs,X   3/4+
            0xDD => {}
            // DEC  abs,X   3/7
            0xDE => {
                let addr = self.addr_absolute_x();
                let val = self.read(addr).wrapping_sub(1);
                self.write(addr, val);
                self.set_zn(val);
            }
            // CPX  imm     2/2
            0xE0 => {}
            // SBC  (zp,X)  2/6
            0xE1 => {}
            // CPX  zp      2/3
            0xE4 => {}
            // SBC  zp      2/3
            0xE5 => {}
            // INC  zp      2/5
            0xE6 => {
                let addr = self.addr_zero_page();
                let val = self.read(addr).wrapping_add(1);
                self.write(addr, val);
                self.set_zn(val);
            }
            // INX  impl    1/2
            0xE8 => {}
            // SBC  imm     2/2
            0xE9 => {}
            // NOP  impl    1/2
            0xEA => {
                // nothing to do
            }
            // CPX  abs     3/4
            0xEC => {}
            // SBC  abs     3/4
            0xED => {}
            // INC  abs     3/6
            0xEE => {
                let addr = self.addr_absolute();
                let val = self.read(addr).wrapping_add(1);
                self.write(addr, val);
                self.set_zn(val);
            }
            // BEQ  rel     2/2*
            0xF0 => {}
            // SBC  (zp),Y  2/5+
            0xF1 => {}
            // SBC  zp,X    2/4
            0xF5 => {}
            // INC  zp,X    2/6
            0xF6 => {
                let addr = self.addr_zero_page_x();
                let val = self.read(addr).wrapping_add(1);
                self.write(addr, val);
                self.set_zn(val);
            }
            // SED  impl    1/2
            0xF8 => {}
            // SBC  abs,Y   3/4+
            0xF9 => {}
            // SBC  abs,X   3/4+
            0xFD => {}
            // INC  abs,X   3/7
            0xFE => {
                let addr = self.addr_absolute_x();
                let val = self.read(addr).wrapping_add(1);
                self.write(addr, val);
                self.set_zn(val);
            }
            // illegal/undocumented opcode
            _ => panic!("illegal"),
        }
    }
}

fn main() {
    let mut cpu = Cpu::new();

    //   LDA #$42   ; A = 0x42
    //   STA $10    ; store A into zero-page $0010
    //   INC $1000  ; increment 0x1000
    //   INC $1000  ; increment again
    //   NOP
    let program = [
        0xA9, 0x42, 0x85, 0x10, 0xEE, 0x00, 0x10, 0xEE, 0x00, 0x10, 0xEA,
    ];

    cpu.memory[0x8000..0x8000 + program.len()].copy_from_slice(&program);

    // reset at $8000
    cpu.memory[0xFFFC] = 0x00;
    cpu.memory[0xFFFD] = 0x80;

    cpu.reset();

    for _ in 0..5 {
        cpu.step();
    }

    assert_eq!(cpu.a, 0x42);
    assert_eq!(cpu.memory[0x10], 0x42);
    assert_eq!(cpu.memory[0x1000], 0x02);
}
