use std::fmt::Write;

use crate::hardware::bus::GalagaBus;
use crate::hardware::machine::GalagaMachine;
use crate::hardware::sound::GalagaSound;
use crate::hardware::traits::Bus;
use crate::hardware::video::GalagaVideo;
use crate::z80::Z80;
use crate::z80::registers::{Flag, Register};

#[inline]
fn r(index: u8) -> String {
    match index {
        0 => "B".to_string(),
        1 => "C".to_string(),
        2 => "D".to_string(),
        3 => "E".to_string(),
        4 => "H".to_string(),
        5 => "L".to_string(),
        6 => "(HL)".to_string(),
        7 => "A".to_string(),
        _ => unreachable!(),
    }
}

#[inline]
fn rp(index: u8) -> String {
    match index {
        0 => "BC".to_string(),
        1 => "DE".to_string(),
        2 => "HL".to_string(),
        3 => "SP".to_string(),
        _ => unreachable!(),
    }
}

#[inline]
fn rp2(index: u8) -> String {
    match index {
        0 => "BC".to_string(),
        1 => "DE".to_string(),
        2 => "HL".to_string(),
        3 => "AF".to_string(),
        _ => unreachable!(),
    }
}

#[inline]
fn cc(index: u8) -> String {
    match index {
        0 => "NZ".to_string(),
        1 => "Z".to_string(),
        2 => "NC".to_string(),
        3 => "C".to_string(),
        4 => "PO".to_string(),
        5 => "PE".to_string(),
        6 => "P".to_string(),
        7 => "M".to_string(),
        _ => unreachable!(),
    }
}

#[inline]
fn alu(index: u8) -> String {
    match index {
        0 => "ADD A,".to_string(),
        1 => "ADC A,".to_string(),
        2 => "SUB".to_string(),
        3 => "SBC A,".to_string(),
        4 => "AND".to_string(),
        5 => "XOR".to_string(),
        6 => "OR".to_string(),
        7 => "CP".to_string(),
        _ => unreachable!(),
    }
}

#[inline]
fn rot(index: u8) -> &'static str {
    match index {
        0 => "RLC",
        1 => "RRC",
        2 => "RL",
        3 => "RR",
        4 => "SLA",
        5 => "SRA",
        6 => "SLL",
        7 => "SRL",
        _ => unreachable!(),
    }
}

#[inline]
fn bli(y: u8, z: u8) -> &'static str {
    match (y, z) {
        (4, 0) => "LDI",
        (4, 1) => "CPI",
        (4, 2) => "INI",
        (4, 3) => "OUTI",
        (5, 0) => "LDD",
        (5, 1) => "CPD",
        (5, 2) => "IND",
        (5, 3) => "OUTD",
        (6, 0) => "LDIR",
        (6, 1) => "CPIR",
        (6, 2) => "INIR",
        (6, 3) => "OTIR",
        (7, 0) => "LDDR",
        (7, 1) => "CPDR",
        (7, 2) => "INDR",
        (7, 3) => "OTDR",
        _ => "NOP (ED)",
    }
}

#[inline]
fn r_indexed(index: u8, idx_reg: Option<(&str, i8)>) -> String {
    match (index, idx_reg) {
        (4, Some((ix, _))) => format!("{ix}H"),
        (5, Some((ix, _))) => format!("{ix}L"),
        (6, Some((ix, d))) => format!("({ix}{d:+})"),
        _ => r(index),
    }
}

#[inline]
fn rp_indexed(index: u8, idx_reg: Option<&str>) -> String {
    match (index, idx_reg) {
        (2, Some(ix)) => ix.to_string(),
        _ => rp(index),
    }
}

fn disassemble_cb(byte: u8, idx_reg: Option<(&str, i8)>) -> String {
    let x = (byte >> 6) & 0x03;
    let y = (byte >> 3) & 0x07;
    let z = byte & 0x07;

    let target = match idx_reg {
        Some((ix, d)) => format!("({ix}{d:+})"),
        None => r(z),
    };

    let base = match x {
        0 => format!("{} {target}", rot(y)),
        1 => format!("BIT {y}, {target}"),
        2 => format!("RES {y}, {target}"),
        3 => format!("SET {y}, {target}"),
        _ => unreachable!(),
    };

    // Undocumented DDCB/FDCB instructions with z != 6 also copy result into r[z]
    if idx_reg.is_some() && z != 6 && x != 1 {
        format!("LD {}, {base}", r(z))
    } else {
        base
    }
}

fn disassemble_ed(byte: u8) -> (String, u16) {
    let x = (byte >> 6) & 0x03;
    let y = (byte >> 3) & 0x07;
    let z = byte & 0x07;
    let p = y >> 1;
    let q = y & 0x01;

    match (x, y, z, p, q) {
        (1, 6, 0, _, _) => ("IN (C)".to_string(), 2),
        (1, _, 0, _, _) => (format!("IN {}, (C)", r(y)), 2),
        (1, 6, 1, _, _) => ("OUT (C), 0".to_string(), 2),
        (1, _, 1, _, _) => (format!("OUT (C), {}", r(y)), 2),
        (1, _, 2, _, 0) => (format!("SBC HL, {}", rp(p)), 2),
        (1, _, 2, _, 1) => (format!("ADC HL, {}", rp(p)), 2),
        (1, _, 3, _, 0) => (format!("LD (nn), {}", rp(p)), 4),
        (1, _, 3, _, 1) => (format!("LD {}, (nn)", rp(p)), 4),
        (1, _, 4, _, _) => ("NEG".to_string(), 2),
        (1, 1, 5, _, _) => ("RETI".to_string(), 2),
        (1, _, 5, _, _) => ("RETN".to_string(), 2),
        (1, _, 6, _, _) => {
            let mode = match y & 0x03 {
                0 | 1 => "0",
                2 => "1",
                3 => "2",
                _ => unreachable!(),
            };
            (format!("IM {mode}"), 2)
        }
        (1, 0, 7, _, _) => ("LD I, A".to_string(), 2),
        (1, 1, 7, _, _) => ("LD R, A".to_string(), 2),
        (1, 2, 7, _, _) => ("LD A, I".to_string(), 2),
        (1, 3, 7, _, _) => ("LD A, R".to_string(), 2),
        (1, 4, 7, _, _) => ("RRD".to_string(), 2),
        (1, 5, 7, _, _) => ("RLD".to_string(), 2),
        (2, 4..=7, 0..=3, _, _) => (bli(y, z).to_string(), 2),
        _ => (format!("ED 0x{byte:02X} (NOP)"), 2),
    }
}

fn disassemble_base(byte: u8, idx_reg: Option<(&str, i8)>) -> (String, u16) {
    let x = (byte >> 6) & 0x03;
    let y = (byte >> 3) & 0x07;
    let z = byte & 0x07;
    let p = y >> 1;
    let q = y & 0x01;

    let ix_name = idx_reg.map(|(name, _)| name);
    let has_disp = (idx_reg.is_some() && x == 0 && y == 6 && matches!(z, 4..=6))
        || (idx_reg.is_some() && x == 1 && (y == 6 || z == 6) && !(y == 6 && z == 6))
        || (idx_reg.is_some() && x == 2 && z == 6);
    let extra = if has_disp { 1 } else { 0 };

    match (x, y, z, p, q) {
        (0, 0, 0, _, _) => ("NOP".to_string(), 1),
        (0, 1, 0, _, _) => ("EX AF, AF'".to_string(), 1),
        (0, 2, 0, _, _) => ("DJNZ d".to_string(), 2),
        (0, 3, 0, _, _) => ("JR d".to_string(), 2),
        (0, 4..=7, 0, _, _) => (format!("JR {}, d", cc(y - 4)), 2),

        (0, _, 1, _, 0) => (format!("LD {}, nn", rp_indexed(p, ix_name)), 3),
        (0, _, 1, _, 1) => (
            format!(
                "ADD {}, {}",
                ix_name.unwrap_or("HL"),
                rp_indexed(p, ix_name)
            ),
            1,
        ),

        (0, _, 2, 0, 0) => ("LD (BC), A".to_string(), 1),
        (0, _, 2, 1, 0) => ("LD (DE), A".to_string(), 1),
        (0, _, 2, 2, 0) => (format!("LD (nn), {}", ix_name.unwrap_or("HL")), 3),
        (0, _, 2, 3, 0) => ("LD (nn), A".to_string(), 3),
        (0, _, 2, 0, 1) => ("LD A, (BC)".to_string(), 1),
        (0, _, 2, 1, 1) => ("LD A, (DE)".to_string(), 1),
        (0, _, 2, 2, 1) => (format!("LD {}, (nn)", ix_name.unwrap_or("HL")), 3),
        (0, _, 2, 3, 1) => ("LD A, (nn)".to_string(), 3),

        (0, _, 3, _, 0) => (format!("INC {}", rp_indexed(p, ix_name)), 1),
        (0, _, 3, _, 1) => (format!("DEC {}", rp_indexed(p, ix_name)), 1),
        (0, _, 4, _, _) => (format!("INC {}", r_indexed(y, idx_reg)), 1 + extra),
        (0, _, 5, _, _) => (format!("DEC {}", r_indexed(y, idx_reg)), 1 + extra),
        (0, _, 6, _, _) => (format!("LD {}, n", r_indexed(y, idx_reg)), 2 + extra),

        (0, 0, 7, _, _) => ("RLCA".to_string(), 1),
        (0, 1, 7, _, _) => ("RRCA".to_string(), 1),
        (0, 2, 7, _, _) => ("RLA".to_string(), 1),
        (0, 3, 7, _, _) => ("RRA".to_string(), 1),
        (0, 4, 7, _, _) => ("DAA".to_string(), 1),
        (0, 5, 7, _, _) => ("CPL".to_string(), 1),
        (0, 6, 7, _, _) => ("SCF".to_string(), 1),
        (0, 7, 7, _, _) => ("CCF".to_string(), 1),

        (1, 6, 6, _, _) => ("HALT".to_string(), 1),
        (1, 6, _, _, _) => (format!("LD {}, {}", r_indexed(6, idx_reg), r(z)), 1 + extra),
        (1, _, 6, _, _) => (format!("LD {}, {}", r(y), r_indexed(6, idx_reg)), 1 + extra),
        (1, _, _, _, _) => (
            format!("LD {}, {}", r_indexed(y, idx_reg), r_indexed(z, idx_reg)),
            1,
        ),

        (2, _, _, _, _) => (format!("{} {}", alu(y), r_indexed(z, idx_reg)), 1 + extra),

        (3, _, 0, _, _) => (format!("RET {}", cc(y)), 1),
        (3, _, 1, _, 0) => (
            format!(
                "POP {}",
                if p == 2 {
                    ix_name.unwrap_or("HL").to_string()
                } else {
                    rp2(p)
                }
            ),
            1,
        ),
        (3, _, 1, 0, 1) => ("RET".to_string(), 1),
        (3, _, 1, 1, 1) => ("EXX".to_string(), 1),
        (3, _, 1, 2, 1) => (format!("JP ({})", ix_name.unwrap_or("HL")), 1),
        (3, _, 1, 3, 1) => (format!("LD SP, {}", ix_name.unwrap_or("HL")), 1),
        (3, _, 2, _, _) => (format!("JP {}, nn", cc(y)), 3),
        (3, 0, 3, _, _) => ("JP nn".to_string(), 3),
        (3, 2, 3, _, _) => ("OUT (n), A".to_string(), 2),
        (3, 3, 3, _, _) => ("IN A, (n)".to_string(), 2),
        (3, 4, 3, _, _) => (format!("EX (SP), {}", ix_name.unwrap_or("HL")), 1),
        (3, 5, 3, _, _) => ("EX DE, HL".to_string(), 1),
        (3, 6, 3, _, _) => ("DI".to_string(), 1),
        (3, 7, 3, _, _) => ("EI".to_string(), 1),
        (3, _, 4, _, _) => (format!("CALL {}, nn", cc(y)), 3),
        (3, _, 5, _, 0) => (
            format!(
                "PUSH {}",
                if p == 2 {
                    ix_name.unwrap_or("HL").to_string()
                } else {
                    rp2(p)
                }
            ),
            1,
        ),
        (3, _, 5, 0, 1) => ("CALL nn".to_string(), 3),
        (3, _, 6, _, _) => (format!("{} n", alu(y)), 2),
        (3, _, 7, _, _) => (format!("RST 0x{:02X}", y * 8), 1),
        _ => (format!("0x{byte:02X} (Unknown)"), 1),
    }
}

/// Returns `(mnemonic, byte_len, active_opcode_byte)`
pub fn disassemble_at(
    machine: &GalagaMachine<Z80, GalagaBus<GalagaSound>, GalagaVideo, GalagaSound>,
    addr: u16,
) -> (String, u16, u8) {
    let b0 = machine.bus.mem_read(addr);
    let b1 = machine.bus.mem_read(addr.wrapping_add(1));

    match b0 {
        0xCB => (disassemble_cb(b1, None), 2, b1),
        0xED => {
            let (mnemonic, len) = disassemble_ed(b1);
            (mnemonic, len, b1)
        }
        0xDD | 0xFD => {
            let ix = if b0 == 0xDD { "IX" } else { "IY" };
            let b2 = machine.bus.mem_read(addr.wrapping_add(2));
            if b1 == 0xCB {
                let b3 = machine.bus.mem_read(addr.wrapping_add(3));
                (disassemble_cb(b3, Some((ix, b2 as i8))), 4, b3)
            } else {
                let (mnemonic, len) = disassemble_base(b1, Some((ix, b2 as i8)));
                (mnemonic, len + 1, b1)
            }
        }
        _ => {
            let (mnemonic, len) = disassemble_base(b0, None);
            (mnemonic, len, b0)
        }
    }
}

fn format_bytes(
    machine: &GalagaMachine<Z80, GalagaBus<GalagaSound>, GalagaVideo, GalagaSound>,
    addr: u16,
    len: u16,
) -> String {
    let mut s = String::with_capacity(12);
    for i in 0..len {
        if i > 0 {
            s.push(' ');
        }
        let _ = write!(s, "{:02X}", machine.bus.mem_read(addr.wrapping_add(i)));
    }
    s
}

pub trait Debugger {
    fn get_memory_at_pc(&self) -> String;
    fn get_cpu_state(&self) -> String;
}

impl Debugger for GalagaMachine<Z80, GalagaBus<GalagaSound>, GalagaVideo, GalagaSound> {
    fn get_memory_at_pc(&self) -> String {
        let center = self.cpu1.state.regs.pc.read();
        let mut addr = center.saturating_sub(10);
        let mut snapped_to_center = false;
        let mut output = String::new();

        for _ in 0..21 {
            // Re-anchor at most once if backward walk landed mid-instruction and stepped past `center`
            if !snapped_to_center && addr >= center {
                addr = center;
                snapped_to_center = true;
            }

            let (opcode, len, _) = disassemble_at(self, addr);
            let bytes = format_bytes(self, addr, len);
            let marker = if addr == center { "--->" } else { "    " };

            let _ = writeln!(output, "{marker}  0x{addr:04X}  {bytes:<11}  {opcode}");
            addr = addr.wrapping_add(len);
        }

        output
    }

    fn get_cpu_state(&self) -> String {
        let regs = &self.cpu1.state.regs;
        let pc = regs.pc.read();
        let pc_view = self.get_memory_at_pc();

        let (opcode, len, op_byte) = disassemble_at(self, pc);
        let bytes = format_bytes(self, pc, len);

        let bytebreakout = {
            let x = (op_byte >> 6) & 0x03;
            let y = (op_byte >> 3) & 0x07;
            let z = op_byte & 0x07;
            let p = y >> 1;
            let q = y & 0x01;

            format!(
                "x: {x}    y: {y}    z: {z}
p: {p}    q: {q}"
            )
        };

        format!(
            "Total Steps/Opcodes: {}    CPU Cycles: {}

Opcode: {bytes}    {opcode}
{bytebreakout}

PC: 0x{:04X}    SP: 0x{:04X}

A: 0x{:02X}
B: 0x{:02X}    C: 0x{:02X}    (BC): 0x{:04X}
D: 0x{:02X}    E: 0x{:02X}    (DE): 0x{:04X}
H: 0x{:02X}    L: 0x{:02X}    (HL): 0x{:04X}

Zero: {}    Sign: {}    Parity: {}    Carry: {}
Half-Carry: {}    Overflow: {}    Add/Subtract: {}

{pc_view}",
            self.total_steps,
            self.total_cycles,
            regs.pc.read(),
            regs.sp.read(),
            regs.main.af.high(),
            regs.main.bc.high(),
            regs.main.bc.low(),
            regs.main.bc.read(),
            regs.main.de.high(),
            regs.main.de.low(),
            regs.main.de.read(),
            regs.main.hl.high(),
            regs.main.hl.low(),
            regs.main.hl.read(),
            regs.flag(Flag::Zero),
            regs.flag(Flag::Sign),
            regs.flag(Flag::ParityOverflow),
            regs.flag(Flag::Carry),
            regs.flag(Flag::HalfCarry),
            regs.flag(Flag::ParityOverflow),
            regs.flag(Flag::AddSub),
        )
    }
}
