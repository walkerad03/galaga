use crate::z80::{CpuState, registers::Flag};

#[inline]
pub fn scf(cpu: &mut CpuState) -> u32 {
    cpu.regs.set_flag(Flag::Carry, true);
    cpu.regs.set_flag(Flag::HalfCarry, false);
    cpu.regs.set_flag(Flag::AddSub, false);

    let a = cpu.regs.main.af.high();
    let f = cpu.regs.main.af.low();
    cpu.regs.main.af.set_low((f & !0x28) | (a & 0x28));

    4
}

#[inline]
pub fn di(cpu: &mut CpuState) -> u32 {
    cpu.iff1 = false;
    cpu.iff2 = false;
    4
}

#[inline]
pub fn ei(cpu: &mut CpuState) -> u32 {
    cpu.iff1 = true;
    cpu.iff2 = true;
    4
}

#[inline]
pub fn im_mode(y: u8, cpu: &mut CpuState) -> u32 {
    cpu.im = match y & 0x03 {
        0 | 1 => 0,
        2 => 1,
        3 => 2,
        _ => unreachable!(),
    };
    8
}

#[inline]
pub fn cpl(cpu: &mut CpuState) -> u32 {
    let res = !cpu.regs.main.af.high();
    cpu.regs.main.af.set_high(res);

    let preserved = cpu.regs.main.af.low() & 0xC5;
    let xy = res & 0x28;
    cpu.regs.main.af.set_low(preserved | xy | 0x12); // Sets H (0x10) and N (0x02)

    4
}

#[inline]
pub fn ccf(cpu: &mut CpuState) -> u32 {
    let a = cpu.regs.main.af.high();
    let f = cpu.regs.main.af.low();

    let old_c = f & 0x01;
    let preserved = f & 0xC4; // Preserve S (0x80), Z (0x40), P/V (0x04)
    let xy = a & 0x28;
    let half_carry = old_c << 4;
    let carry = old_c ^ 0x01;

    cpu.regs
        .main
        .af
        .set_low(preserved | xy | half_carry | carry);

    4
}

#[inline]
pub fn daa(cpu: &mut CpuState) -> u32 {
    let a = cpu.regs.main.af.high();
    let f = cpu.regs.main.af.low();

    let n = (f & 0x02) != 0;
    let h = (f & 0x10) != 0;
    let c = (f & 0x01) != 0;

    let mut diff: u8 = 0;
    let mut new_c: u8 = 0;

    if h || (a & 0x0F) > 0x09 {
        diff |= 0x06;
    }

    if c || a > 0x99 {
        diff |= 0x60;
        new_c = 1;
    }

    let res = if n {
        a.wrapping_sub(diff)
    } else {
        a.wrapping_add(diff)
    };

    cpu.regs.main.af.set_high(res);

    let sign = res & 0x80;
    let zero = if res == 0 { 0x40 } else { 0 };
    let xy = res & 0x28;
    let half_carry = (a ^ res) & 0x10;
    let parity = if res.count_ones() % 2 == 0 { 0x04 } else { 0 };
    let add_sub = f & 0x02;

    cpu.regs
        .main
        .af
        .set_low(sign | zero | xy | half_carry | parity | add_sub | new_c);

    4
}

#[inline]
pub fn neg(cpu: &mut CpuState) -> u32 {
    let a = cpu.regs.main.af.high();
    let res = 0u8.wrapping_sub(a);
    cpu.regs.main.af.set_high(res);

    let sign = res & 0x80;
    let zero = if res == 0 { 0x40 } else { 0 };
    let xy = res & 0x28;
    let half_carry = if (a & 0x0F) != 0 { 0x10 } else { 0 };
    let overflow = if a == 0x80 { 0x04 } else { 0 };
    let carry = if a != 0x00 { 0x01 } else { 0 };

    cpu.regs
        .main
        .af
        .set_low(sign | zero | xy | half_carry | overflow | 0x02 | carry);

    8
}
