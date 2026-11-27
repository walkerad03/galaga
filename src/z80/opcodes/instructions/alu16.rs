use crate::z80::{CpuState, registers::Register};

#[inline]
pub fn inc_dec_rp(p: u8, q: u8, cpu: &mut CpuState) -> u32 {
    let delta: u16 = if q == 0 { 1 } else { u16::MAX };

    match p {
        0 => {
            let v = cpu.regs.main.bc.read().wrapping_add(delta);
            cpu.regs.main.bc.write(v);
        }
        1 => {
            let v = cpu.regs.main.de.read().wrapping_add(delta);
            cpu.regs.main.de.write(v);
        }
        2 => {
            let v = cpu.regs.main.hl.read().wrapping_add(delta);
            cpu.regs.main.hl.write(v);
        }
        3 => {
            let v = cpu.regs.sp.read().wrapping_add(delta);
            cpu.regs.sp.write(v);
        }
        _ => unreachable!(),
    }

    6
}

pub fn add_ix_iy_rp(use_ix: bool, p: u8, cpu: &mut CpuState) -> u32 {
    let base = if use_ix {
        cpu.regs.ix.read()
    } else {
        cpu.regs.iy.read()
    };

    let addend = match p {
        0 => cpu.regs.main.bc.read(),
        1 => cpu.regs.main.de.read(),
        2 => base, // p = 2 adds IX to IX (or IY to IY)
        3 => cpu.regs.sp.read(),
        _ => unreachable!(),
    };

    let sum = (base as u32) + (addend as u32);
    let result = sum as u16;

    if use_ix {
        cpu.regs.ix.write(result);
    } else {
        cpu.regs.iy.write(result);
    }

    // Preserve S (0x80), Z (0x40), and P/V (0x04); clear N (0x02)
    let preserved = cpu.regs.main.af.low() & 0xC4;
    let xy = ((result >> 8) as u8) & 0x28;
    let half_carry = if ((base & 0x0FFF) + (addend & 0x0FFF)) > 0x0FFF {
        0x10
    } else {
        0
    };
    let carry = if sum > 0xFFFF { 0x01 } else { 0 };

    cpu.regs
        .main
        .af
        .set_low(preserved | xy | half_carry | carry);

    15
}

#[inline]
pub fn add_hl_ss(p: u8, cpu: &mut CpuState) -> u32 {
    let hl = cpu.regs.main.hl.read();
    let ss = match p {
        0 => cpu.regs.main.bc.read(),
        1 => cpu.regs.main.de.read(),
        2 => hl,
        3 => cpu.regs.sp.read(),
        _ => unreachable!(),
    };

    let sum = (hl as u32) + (ss as u32);
    let result = sum as u16;
    cpu.regs.main.hl.write(result);

    // Preserve S (0x80), Z (0x40), P/V (0x04); reset N (0x02)
    let preserved = cpu.regs.main.af.low() & 0xC4;
    let xy = ((result >> 8) as u8) & 0x28;
    let half_carry = if ((hl & 0x0FFF) + (ss & 0x0FFF)) > 0x0FFF {
        0x10
    } else {
        0
    };
    let carry = if sum > 0xFFFF { 0x01 } else { 0 };

    cpu.regs
        .main
        .af
        .set_low(preserved | xy | half_carry | carry);

    11
}

#[inline]
fn read_rp(p: u8, cpu: &CpuState) -> u16 {
    match p {
        0 => cpu.regs.main.bc.read(),
        1 => cpu.regs.main.de.read(),
        2 => cpu.regs.main.hl.read(),
        3 => cpu.regs.sp.read(),
        _ => unreachable!(),
    }
}

#[inline]
pub fn sbc_hl_rp(p: u8, cpu: &mut CpuState) -> u32 {
    let hl = cpu.regs.main.hl.read();
    let rp = read_rp(p, cpu);
    let c = (cpu.regs.main.af.low() & 0x01) as u32;

    let diff = (hl as u32).wrapping_sub(rp as u32).wrapping_sub(c);
    let result = diff as u16;
    cpu.regs.main.hl.write(result);

    let hi = (result >> 8) as u8;
    let sign = hi & 0x80;
    let zero = if result == 0 { 0x40 } else { 0 };
    let xy = hi & 0x28;
    let half_carry = if (hl & 0x0FFF) < (rp & 0x0FFF) + (c as u16) {
        0x10
    } else {
        0
    };
    let overflow = if ((hl ^ rp) & (hl ^ result) & 0x8000) != 0 {
        0x04
    } else {
        0
    };
    let carry = if (hl as u32) < (rp as u32) + c {
        0x01
    } else {
        0
    };

    cpu.regs
        .main
        .af
        .set_low(sign | zero | xy | half_carry | overflow | 0x02 | carry);

    15
}

#[inline]
pub fn adc_hl_rp(p: u8, cpu: &mut CpuState) -> u32 {
    let hl = cpu.regs.main.hl.read();
    let rp = read_rp(p, cpu);
    let c = (cpu.regs.main.af.low() & 0x01) as u32;

    let sum = (hl as u32) + (rp as u32) + c;
    let result = sum as u16;
    cpu.regs.main.hl.write(result);

    let hi = (result >> 8) as u8;
    let sign = hi & 0x80;
    let zero = if result == 0 { 0x40 } else { 0 };
    let xy = hi & 0x28;
    let half_carry = if (hl & 0x0FFF) + (rp & 0x0FFF) + (c as u16) > 0x0FFF {
        0x10
    } else {
        0
    };
    let overflow = if (!(hl ^ rp) & (hl ^ result) & 0x8000) != 0 {
        0x04
    } else {
        0
    };
    let carry = if sum > 0xFFFF { 0x01 } else { 0 };

    cpu.regs
        .main
        .af
        .set_low(sign | zero | xy | half_carry | overflow | carry);

    15
}

#[inline]
pub fn inc_dec_ix_iy(use_ix: bool, q: u8, cpu: &mut CpuState) -> u32 {
    let reg = if use_ix {
        &mut cpu.regs.ix
    } else {
        &mut cpu.regs.iy
    };

    let val = reg.read();
    let next = if q == 0 {
        val.wrapping_add(1)
    } else {
        val.wrapping_sub(1)
    };
    reg.write(next);

    10
}
