use crate::{
    hardware::traits::Bus,
    z80::{CpuState, opcodes::instructions::tables::check_condition, registers::Register},
};

pub fn rst_p<B: Bus>(y: u8, cpu: &mut CpuState, bus: &mut B) -> u32 {
    let pc = cpu.regs.pc.read();
    let sp = cpu.regs.sp.read().wrapping_sub(2);

    cpu.regs.sp.write(sp);
    bus.mem_write(sp, pc as u8);
    bus.mem_write(sp.wrapping_add(1), (pc >> 8) as u8);

    cpu.regs.pc.write((y as u16) << 3);
    11
}

pub fn ret<B: Bus>(cpu: &mut CpuState, bus: &mut B) -> u32 {
    let sp = cpu.regs.sp.read();
    let lo = bus.mem_read(sp) as u16;
    let hi = bus.mem_read(sp.wrapping_add(1)) as u16;
    cpu.regs.sp.write(sp.wrapping_add(2));
    cpu.regs.pc.write((hi << 8) | lo);
    10
}

#[inline]
fn push_pc_and_jump<B: Bus>(target: u16, cpu: &mut CpuState, bus: &mut B) {
    let return_addr = cpu.regs.pc.read();
    let sp = cpu.regs.sp.read().wrapping_sub(2);

    cpu.regs.sp.write(sp);
    bus.mem_write(sp, return_addr as u8);
    bus.mem_write(sp.wrapping_add(1), (return_addr >> 8) as u8);

    cpu.regs.pc.write(target);
}

#[inline]
pub fn call_nn<B: Bus>(cpu: &mut CpuState, bus: &mut B) -> u32 {
    let target = cpu.fetch_word(bus);
    push_pc_and_jump(target, cpu, bus);
    17
}

#[inline]
pub fn call_cc_nn<B: Bus>(y: u8, cpu: &mut CpuState, bus: &mut B) -> u32 {
    let target = cpu.fetch_word(bus);
    if check_condition(y, cpu) {
        push_pc_and_jump(target, cpu, bus);
        17
    } else {
        10
    }
}

#[inline]
pub fn ret_cc<B: Bus>(y: u8, cpu: &mut CpuState, bus: &mut B) -> u32 {
    if check_condition(y, cpu) {
        let sp = cpu.regs.sp.read();
        let lo = bus.mem_read(sp) as u16;
        let hi = bus.mem_read(sp.wrapping_add(1)) as u16;
        cpu.regs.sp.write(sp.wrapping_add(2));
        cpu.regs.pc.write((hi << 8) | lo);
        11
    } else {
        5
    }
}

#[inline]
pub fn retn<B: Bus>(cpu: &mut CpuState, bus: &mut B) -> u32 {
    let sp = cpu.regs.sp.read();
    let lo = bus.mem_read(sp) as u16;
    let hi = bus.mem_read(sp.wrapping_add(1)) as u16;

    cpu.regs.sp.write(sp.wrapping_add(2));
    cpu.regs.pc.write((hi << 8) | lo);
    cpu.iff1 = cpu.iff2;

    14
}

#[inline]
pub fn reti<B: Bus>(cpu: &mut CpuState, bus: &mut B) -> u32 {
    let sp = cpu.regs.sp.read();
    let lo = bus.mem_read(sp) as u16;
    let hi = bus.mem_read(sp.wrapping_add(1)) as u16;

    cpu.regs.sp.write(sp.wrapping_add(2));
    cpu.regs.pc.write((hi << 8) | lo);
    cpu.iff1 = cpu.iff2;

    14
}
