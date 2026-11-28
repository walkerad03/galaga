use crate::{
    hardware::traits::Bus,
    z80::{CpuState, registers::Register},
};

pub fn out_n_a<B: Bus>(cpu: &mut CpuState, bus: &mut B) -> u32 {
    let port = cpu.fetch_byte(bus);
    let a = cpu.regs.main.af.high();
    let addr = ((a as u16) << 8) | (port as u16);
    bus.io_write(addr, a);
    11
}

#[inline]
fn io_block_flags(val: u8, next_b: u8, addr_sum: u16, cpu: &mut CpuState) {
    let sign = next_b & 0x80;
    let zero = if next_b == 0 { 0x40 } else { 0 };
    let xy = next_b & 0x28;
    let n_flag = (val & 0x80) >> 6; // Bit 7 of transferred byte -> N flag (0x02)
    let carry = if addr_sum > 0xFF { 0x11 } else { 0x00 }; // Sets both H (0x10) and C (0x01)
    let p_in = ((addr_sum as u8) & 0x07) ^ next_b;
    let pv = if p_in.count_ones() % 2 == 0 { 0x04 } else { 0 };

    cpu.regs
        .main
        .af
        .set_low(sign | zero | xy | pv | n_flag | carry);
}

#[inline]
fn in_block_step<B: Bus>(inc: bool, cpu: &mut CpuState, bus: &mut B) -> bool {
    let bc = cpu.regs.main.bc.read();
    let hl = cpu.regs.main.hl.read();
    let val = bus.io_read(bc);
    bus.mem_write(hl, val);

    let next_b = cpu.regs.main.bc.high().wrapping_sub(1);
    cpu.regs.main.bc.set_high(next_b);

    let c = cpu.regs.main.bc.low();
    let next_hl = if inc {
        hl.wrapping_add(1)
    } else {
        hl.wrapping_sub(1)
    };
    cpu.regs.main.hl.write(next_hl);

    let c_adj = if inc {
        c.wrapping_add(1)
    } else {
        c.wrapping_sub(1)
    };
    let addr_sum = (val as u16) + (c_adj as u16);
    io_block_flags(val, next_b, addr_sum, cpu);

    next_b != 0
}

#[inline]
fn out_block_step<B: Bus>(inc: bool, cpu: &mut CpuState, bus: &mut B) -> bool {
    let hl = cpu.regs.main.hl.read();
    let val = bus.mem_read(hl);

    let next_b = cpu.regs.main.bc.high().wrapping_sub(1);
    cpu.regs.main.bc.set_high(next_b);

    let bc = cpu.regs.main.bc.read(); // Hardware puts decremented B on upper address bus
    bus.io_write(bc, val);

    let next_hl = if inc {
        hl.wrapping_add(1)
    } else {
        hl.wrapping_sub(1)
    };
    cpu.regs.main.hl.write(next_hl);

    let addr_sum = (val as u16) + ((next_hl & 0xFF) as u16);
    io_block_flags(val, next_b, addr_sum, cpu);

    next_b != 0
}

#[inline]
pub fn ini<B: Bus>(cpu: &mut CpuState, bus: &mut B) -> u32 {
    in_block_step(true, cpu, bus);
    16
}

#[inline]
pub fn ind<B: Bus>(cpu: &mut CpuState, bus: &mut B) -> u32 {
    in_block_step(false, cpu, bus);
    16
}

#[inline]
pub fn inir<B: Bus>(cpu: &mut CpuState, bus: &mut B) -> u32 {
    if in_block_step(true, cpu, bus) {
        let pc = cpu.regs.pc.read().wrapping_sub(2);
        cpu.regs.pc.write(pc);
        21
    } else {
        16
    }
}

#[inline]
pub fn indr<B: Bus>(cpu: &mut CpuState, bus: &mut B) -> u32 {
    if in_block_step(false, cpu, bus) {
        let pc = cpu.regs.pc.read().wrapping_sub(2);
        cpu.regs.pc.write(pc);
        21
    } else {
        16
    }
}

#[inline]
pub fn outi<B: Bus>(cpu: &mut CpuState, bus: &mut B) -> u32 {
    out_block_step(true, cpu, bus);
    16
}

#[inline]
pub fn outd<B: Bus>(cpu: &mut CpuState, bus: &mut B) -> u32 {
    out_block_step(false, cpu, bus);
    16
}

#[inline]
pub fn otir<B: Bus>(cpu: &mut CpuState, bus: &mut B) -> u32 {
    if out_block_step(true, cpu, bus) {
        let pc = cpu.regs.pc.read().wrapping_sub(2);
        cpu.regs.pc.write(pc);
        21
    } else {
        16
    }
}

#[inline]
pub fn otdr<B: Bus>(cpu: &mut CpuState, bus: &mut B) -> u32 {
    if out_block_step(false, cpu, bus) {
        let pc = cpu.regs.pc.read().wrapping_sub(2);
        cpu.regs.pc.write(pc);
        21
    } else {
        16
    }
}

#[inline]
pub fn in_r_c<B: Bus>(y: u8, cpu: &mut CpuState, bus: &mut B) -> u32 {
    let bc = cpu.regs.main.bc.read();
    let val = bus.io_read(bc);

    match y {
        0 => cpu.regs.main.bc.set_high(val), // IN B, (C)
        1 => cpu.regs.main.bc.set_low(val),  // IN C, (C)
        2 => cpu.regs.main.de.set_high(val), // IN D, (C)
        3 => cpu.regs.main.de.set_low(val),  // IN E, (C)
        4 => cpu.regs.main.hl.set_high(val), // IN H, (C)
        5 => cpu.regs.main.hl.set_low(val),  // IN L, (C)
        6 => {}                              // IN (C) / IN F, (C): flags only
        7 => cpu.regs.main.af.set_high(val), // IN A, (C)
        _ => unreachable!(),
    }

    let mut f = cpu.regs.main.af.low() & 0x01;
    f |= val & 0xA8;
    if val == 0 {
        f |= 0x40;
    }
    if val.count_ones() % 2 == 0 {
        f |= 0x04;
    }

    cpu.regs.main.af.set_low(f);
    12
}

#[inline]
pub fn out_c_r<B: Bus>(y: u8, cpu: &mut CpuState, bus: &mut B) -> u32 {
    let bc = cpu.regs.main.bc.read();
    let val = match y {
        0 => cpu.regs.main.bc.high(), // OUT (C), B
        1 => cpu.regs.main.bc.low(),  // OUT (C), C
        2 => cpu.regs.main.de.high(), // OUT (C), D
        3 => cpu.regs.main.de.low(),  // OUT (C), E
        4 => cpu.regs.main.hl.high(), // OUT (C), H
        5 => cpu.regs.main.hl.low(),  // OUT (C), L
        6 => 0x00,                    // OUT (C), 0 (NMOS Z80 behavior)
        7 => cpu.regs.main.af.high(), // OUT (C), A
        _ => unreachable!(),
    };

    bus.io_write(bc, val);
    12
}

#[inline]
pub fn in_a_n<B: Bus>(cpu: &mut CpuState, bus: &mut B) -> u32 {
    let n = cpu.fetch_byte(bus);
    let a = cpu.regs.main.af.high();
    let port = ((a as u16) << 8) | (n as u16);
    let val = bus.io_read(port);
    cpu.regs.main.af.set_high(val);
    11
}
