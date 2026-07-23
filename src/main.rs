#[derive(Default)]
struct Registers {
    a: u8,
    x: u8,
    y: u8,
    pc: u16,
    sp: u8,
    p: StatusRegister,
}

macro_rules! bit {
    ($x:expr) => {
        1 << $x
    };
}

bitflags::bitflags! {
    #[derive(Default, Clone, Copy)]
    struct StatusRegister: u8 {
        // set by arithmetic op
        const NEGATIVE = bit!(7);
        // set by arithmetic op
        const OVERFLOW = bit!(6);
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

const PAGE_SIZE: u16 = 0x00FF;
const STACK_START: u16 = 0x0100;

fn main() {
    let mut regs = Registers::default();

    let mut memory = [0x00u8; 0x10000];

    loop {
        // fetch
        let op = memory[regs.pc as usize];
        regs.pc += 1;
        // decode and execute
        // impl - no operand
        // imm - the exact byte is the opperand
        // zp - 1 byte zero page address
        // abs - full 2 byte address
        // rel - signed byte relative to PC
        //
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
            0x81 => {}
            // STY  zp      2/3
            0x84 => {}
            // STA  zp      2/3
            0x85 => {}
            // STX  zp      2/3
            0x86 => {}
            // DEY  impl    1/2
            0x88 => {}
            // TXA  impl    1/2
            0x8A => {}
            // STY  abs     3/4
            0x8C => {}
            // STA  abs     3/4
            0x8D => {}
            // STX  abs     3/4
            0x8E => {}
            // BCC  rel     2/2*
            0x90 => {}
            // STA  (zp),Y  2/6
            0x91 => {}
            // STY  zp,X    2/4
            0x94 => {}
            // STA  zp,X    2/4
            0x95 => {}
            // STX  zp,Y    2/4
            0x96 => {}
            // TYA  impl    1/2
            0x98 => {}
            // STA  abs,Y   3/5
            0x99 => {}
            // TXS  impl    1/2
            0x9A => {}
            // STA  abs,X   3/5
            0x9D => {}
            // LDY  imm     2/2
            0xA0 => {}
            // LDA  (zp,X)  2/6
            0xA1 => {}
            // LDX  imm     2/2
            0xA2 => {}
            // LDY  zp      2/3
            0xA4 => {}
            // LDA  zp      2/3
            0xA5 => {}
            // LDX  zp      2/3
            0xA6 => {}
            // TAY  impl    1/2
            0xA8 => {}
            // LDA  imm     2/2
            0xA9 => {}
            // TAX  impl    1/2
            0xAA => {}
            // LDY  abs     3/4
            0xAC => {}
            // LDA  abs     3/4
            0xAD => {}
            // LDX  abs     3/4
            0xAE => {}
            // BCS  rel     2/2*
            0xB0 => {}
            // LDA  (zp),Y  2/5+
            0xB1 => {}
            // LDY  zp,X    2/4
            0xB4 => {}
            // LDA  zp,X    2/4
            0xB5 => {}
            // LDX  zp,Y    2/4
            0xB6 => {}
            // CLV  impl    1/2
            0xB8 => {}
            // LDA  abs,Y   3/4+
            0xB9 => {}
            // TSX  impl    1/2
            0xBA => {}
            // LDY  abs,X   3/4+
            0xBC => {}
            // LDA  abs,X   3/4+
            0xBD => {}
            // LDX  abs,Y   3/4+
            0xBE => {}
            // CPY  imm     2/2
            0xC0 => {}
            // CMP  (zp,X)  2/6
            0xC1 => {}
            // CPY  zp      2/3
            0xC4 => {}
            // CMP  zp      2/3
            0xC5 => {}
            // DEC  zp      2/5
            0xC6 => {}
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
            0xCE => {}
            // BNE  rel     2/2*
            0xD0 => {}
            // CMP  (zp),Y  2/5+
            0xD1 => {}
            // CMP  zp,X    2/4
            0xD5 => {}
            // DEC  zp,X    2/6
            0xD6 => {}
            // CLD  impl    1/2
            0xD8 => {}
            // CMP  abs,Y   3/4+
            0xD9 => {}
            // CMP  abs,X   3/4+
            0xDD => {}
            // DEC  abs,X   3/7
            0xDE => {}
            // CPX  imm     2/2
            0xE0 => {}
            // SBC  (zp,X)  2/6
            0xE1 => {}
            // CPX  zp      2/3
            0xE4 => {}
            // SBC  zp      2/3
            0xE5 => {}
            // INC  zp      2/5
            0xE6 => {}
            // INX  impl    1/2
            0xE8 => {}
            // SBC  imm     2/2
            0xE9 => {}
            // NOP  impl    1/2
            0xEA => {}
            // CPX  abs     3/4
            0xEC => {}
            // SBC  abs     3/4
            0xED => {}
            // INC  abs     3/6
            0xEE => {}
            // BEQ  rel     2/2*
            0xF0 => {}
            // SBC  (zp),Y  2/5+
            0xF1 => {}
            // SBC  zp,X    2/4
            0xF5 => {}
            // INC  zp,X    2/6
            0xF6 => {}
            // SED  impl    1/2
            0xF8 => {}
            // SBC  abs,Y   3/4+
            0xF9 => {}
            // SBC  abs,X   3/4+
            0xFD => {}
            // INC  abs,X   3/7
            0xFE => {}
            // illegal/undocumented opcode
            _ => {}
        }
    }
}
