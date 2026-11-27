use crate::{
    hardware::traits::Bus,
    z80::{
        CpuState,
        registers::{Flag, Register},
    },
};

#[inline]
pub fn read_reg_or_hl<B: Bus>(idx: u8, cpu: &mut CpuState, bus: &mut B) -> (u8, u32) {
    match idx {
        0 => (cpu.regs.main.bc.high(), 4),
        1 => (cpu.regs.main.bc.low(), 4),
        2 => (cpu.regs.main.de.high(), 4),
        3 => (cpu.regs.main.de.low(), 4),
        4 => (cpu.regs.main.hl.high(), 4),
        5 => (cpu.regs.main.hl.low(), 4),
        6 => {
            let hl = cpu.regs.main.hl.read();
            (bus.mem_read(hl), 7)
        }
        7 => (cpu.regs.main.af.high(), 4),
        _ => unreachable!(),
    }
}

#[inline]
pub fn write_reg_or_hl<B: Bus>(idx: u8, val: u8, cpu: &mut CpuState, bus: &mut B) -> u32 {
    match idx {
        0 => {
            cpu.regs.main.bc.set_high(val);
            4
        }
        1 => {
            cpu.regs.main.bc.set_low(val);
            4
        }
        2 => {
            cpu.regs.main.de.set_high(val);
            4
        }
        3 => {
            cpu.regs.main.de.set_low(val);
            4
        }
        4 => {
            cpu.regs.main.hl.set_high(val);
            4
        }
        5 => {
            cpu.regs.main.hl.set_low(val);
            4
        }
        6 => {
            let hl = cpu.regs.main.hl.read();
            bus.mem_write(hl, val);
            7
        }
        7 => {
            cpu.regs.main.af.set_high(val);
            4
        }
        _ => unreachable!(),
    }
}

#[inline]
pub fn check_condition(cc: u8, cpu: &CpuState) -> bool {
    match cc {
        0 => !cpu.regs.flag(Flag::Zero),           // NZ
        1 => cpu.regs.flag(Flag::Zero),            // Z
        2 => !cpu.regs.flag(Flag::Carry),          // NC
        3 => cpu.regs.flag(Flag::Carry),           // C
        4 => !cpu.regs.flag(Flag::ParityOverflow), // PO
        5 => cpu.regs.flag(Flag::ParityOverflow),  // PE
        6 => !cpu.regs.flag(Flag::Sign),           // P (positive / sign clear)
        7 => cpu.regs.flag(Flag::Sign),            // M (minus / sign set)
        _ => unreachable!(),
    }
}
