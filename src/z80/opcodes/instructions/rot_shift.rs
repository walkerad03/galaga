use crate::{
    hardware::traits::Bus,
    z80::{
        CpuState,
        opcodes::instructions::tables::{read_reg_or_hl, write_reg_or_hl},
        registers::Register,
    },
};

#[inline]
fn parity_even(v: u8) -> bool {
    v.count_ones() % 2 == 0
}

#[inline]
pub fn rot_shift_r<B: Bus>(y: u8, z: u8, cpu: &mut CpuState, bus: &mut B) -> u32 {
    let (val, _) = read_reg_or_hl(z, cpu, bus);

    let (res, carry) = match y {
        0 => {
            // RLC
            let c = val >> 7;
            ((val << 1) | c, c)
        }
        1 => {
            // RRC
            let c = val & 1;
            ((val >> 1) | (c << 7), c)
        }
        2 => {
            // RL
            let old_c = cpu.regs.main.af.low() & 0x01;
            let c = val >> 7;
            ((val << 1) | old_c, c)
        }
        3 => {
            // RR
            let old_c = cpu.regs.main.af.low() & 0x01;
            let c = val & 1;
            ((val >> 1) | (old_c << 7), c)
        }
        4 => {
            // SLA
            let c = val >> 7;
            (val << 1, c)
        }
        5 => {
            // SRA (arithmetic right shift preserves bit 7)
            let c = val & 1;
            ((val >> 1) | (val & 0x80), c)
        }
        6 => {
            // SLL (undocumented: shifts 1 into bit 0)
            let c = val >> 7;
            ((val << 1) | 0x01, c)
        }
        7 => {
            // SRL (logical right shift)
            let c = val & 1;
            (val >> 1, c)
        }
        _ => unreachable!(),
    };

    write_reg_or_hl(z, res, cpu, bus);

    let sign = res & 0x80;
    let zero = if res == 0 { 0x40 } else { 0 };
    let xy = res & 0x28;
    let pv = if parity_even(res) { 0x04 } else { 0 };
    cpu.regs.main.af.set_low(sign | zero | xy | pv | carry);

    if z == 6 { 15 } else { 8 }
}

#[inline]
pub fn bit_y_r<B: Bus>(y: u8, z: u8, cpu: &mut CpuState, bus: &mut B) -> u32 {
    let (val, _) = read_reg_or_hl(z, cpu, bus);
    let bit_set = (val & (1 << y)) != 0;

    let zero = if bit_set { 0 } else { 0x40 };
    let sign = if y == 7 && bit_set { 0x80 } else { 0 };
    let pv = if bit_set { 0 } else { 0x04 };
    let half_carry = 0x10;
    let carry = cpu.regs.main.af.low() & 0x01;
    let xy = if z == 6 { 0 } else { val & 0x28 };

    cpu.regs
        .main
        .af
        .set_low(sign | zero | xy | half_carry | pv | carry);

    if z == 6 { 12 } else { 8 }
}

/// CB Quadrant 2 (`x = 2`): `RES y, r` / `RES y, (HL)` (opcodes 0x80..=0xBF)
#[inline]
pub fn res_y_r<B: Bus>(y: u8, z: u8, cpu: &mut CpuState, bus: &mut B) -> u32 {
    let (val, _) = read_reg_or_hl(z, cpu, bus);
    write_reg_or_hl(z, val & !(1 << y), cpu, bus);
    if z == 6 { 15 } else { 8 }
}

/// CB Quadrant 3 (`x = 3`): `SET y, r` / `SET y, (HL)` (opcodes 0xC0..=0xFF)
#[inline]
pub fn set_y_r<B: Bus>(y: u8, z: u8, cpu: &mut CpuState, bus: &mut B) -> u32 {
    let (val, _) = read_reg_or_hl(z, cpu, bus);
    write_reg_or_hl(z, val | (1 << y), cpu, bus);
    if z == 6 { 15 } else { 8 }
}

#[inline]
fn write_acc_rotate(res: u8, carry: u8, cpu: &mut CpuState) -> u32 {
    cpu.regs.main.af.set_high(res);
    let preserved = cpu.regs.main.af.low() & 0xC4;
    let xy = res & 0x28;
    cpu.regs.main.af.set_low(preserved | xy | carry);
    4
}

#[inline]
pub fn rlca(cpu: &mut CpuState) -> u32 {
    let a = cpu.regs.main.af.high();
    let carry = a >> 7;
    write_acc_rotate((a << 1) | carry, carry, cpu)
}

#[inline]
pub fn rrca(cpu: &mut CpuState) -> u32 {
    let a = cpu.regs.main.af.high();
    let carry = a & 0x01;
    write_acc_rotate((a >> 1) | (carry << 7), carry, cpu)
}

#[inline]
pub fn rla(cpu: &mut CpuState) -> u32 {
    let a = cpu.regs.main.af.high();
    let old_c = cpu.regs.main.af.low() & 0x01;
    let carry = a >> 7;
    write_acc_rotate((a << 1) | old_c, carry, cpu)
}

#[inline]
pub fn rra(cpu: &mut CpuState) -> u32 {
    let a = cpu.regs.main.af.high();
    let old_c = cpu.regs.main.af.low() & 0x01;
    let carry = a & 0x01;
    write_acc_rotate((a >> 1) | (old_c << 7), carry, cpu)
}

#[inline]
fn finish_nibble_rotate(new_a: u8, cpu: &mut CpuState) -> u32 {
    cpu.regs.main.af.set_high(new_a);

    let carry = cpu.regs.main.af.low() & 0x01;
    let sign = new_a & 0x80;
    let zero = if new_a == 0 { 0x40 } else { 0 };
    let xy = new_a & 0x28;
    let pv = if parity_even(new_a) { 0x04 } else { 0 };

    cpu.regs.main.af.set_low(sign | zero | xy | pv | carry);

    18
}

#[inline]
pub fn rrd<B: Bus>(cpu: &mut CpuState, bus: &mut B) -> u32 {
    let a = cpu.regs.main.af.high();
    let hl = cpu.regs.main.hl.read();
    let mem = bus.mem_read(hl);

    let new_mem = (a << 4) | (mem >> 4);
    let new_a = (a & 0xF0) | (mem & 0x0F);

    bus.mem_write(hl, new_mem);
    finish_nibble_rotate(new_a, cpu)
}

#[inline]
pub fn rld<B: Bus>(cpu: &mut CpuState, bus: &mut B) -> u32 {
    let a = cpu.regs.main.af.high();
    let hl = cpu.regs.main.hl.read();
    let mem = bus.mem_read(hl);

    let new_mem = (mem << 4) | (a & 0x0F);
    let new_a = (a & 0xF0) | (mem >> 4);

    bus.mem_write(hl, new_mem);
    finish_nibble_rotate(new_a, cpu)
}
