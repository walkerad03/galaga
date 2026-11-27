use crate::{
    hardware::traits::Bus,
    z80::{CpuState, opcodes::instructions::tables::check_condition, registers::Register},
};

#[inline]
pub fn jp_nn<B: Bus>(cpu: &mut CpuState, bus: &mut B) -> u32 {
    let addr = cpu.fetch_word(bus);
    cpu.regs.pc.write(addr);
    10
}

#[inline]
pub fn djnz_e<B: Bus>(cpu: &mut CpuState, bus: &mut B) -> u32 {
    let offset = cpu.fetch_byte(bus) as i8;

    let b = cpu.regs.main.bc.high().wrapping_sub(1);
    cpu.regs.main.bc.set_high(b);

    if b != 0 {
        let pc = cpu.regs.pc.read();
        cpu.regs.pc.write(pc.wrapping_add_signed(offset as i16));
        13
    } else {
        8
    }
}

#[inline]
pub fn jr_cc_d<B: Bus>(y: u8, cpu: &mut CpuState, bus: &mut B) -> u32 {
    let offset = cpu.fetch_byte(bus) as i8;

    if check_condition(y - 4, cpu) {
        let pc = cpu.regs.pc.read();
        cpu.regs.pc.write(pc.wrapping_add_signed(offset as i16));
        12
    } else {
        7
    }
}

#[inline]
pub fn jp_cc_nn<B: Bus>(y: u8, cpu: &mut CpuState, bus: &mut B) -> u32 {
    let addr = cpu.fetch_word(bus);
    if check_condition(y, cpu) {
        cpu.regs.pc.write(addr);
    }
    10
}

#[inline]
pub fn jp_hl(cpu: &mut CpuState) -> u32 {
    let addr = cpu.regs.main.hl.read();
    cpu.regs.pc.write(addr);
    4
}

#[inline]
pub fn jp_ix_iy(use_ix: bool, cpu: &mut CpuState) -> u32 {
    let addr = if use_ix {
        cpu.regs.ix.read()
    } else {
        cpu.regs.iy.read()
    };
    cpu.regs.pc.write(addr);
    8
}

#[inline]
pub fn jr_e<B: Bus>(cpu: &mut CpuState, bus: &mut B) -> u32 {
    let offset = cpu.fetch_byte(bus) as i8 as i16 as u16;
    let pc = cpu.regs.pc.read();
    cpu.regs.pc.write(pc.wrapping_add(offset));
    12
}
