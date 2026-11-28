use crate::{
    hardware::traits::Bus,
    z80::{
        CpuState,
        opcodes::instructions::{
            load8::indexed_addr,
            tables::{read_reg_or_hl, write_reg_or_hl},
        },
        registers::{Flag, Register},
    },
};

#[inline]
pub fn execute<B: Bus>(y: u8, z: u8, cpu: &mut CpuState, bus: &mut B) -> u32 {
    let (val, cycles) = read_operand(z, cpu, bus);
    apply_op(y, val, cpu);
    cycles
}

#[allow(dead_code)]
#[inline]
pub fn execute_imm<B: Bus>(y: u8, cpu: &mut CpuState, bus: &mut B) -> u32 {
    let val = cpu.fetch_byte(bus);
    apply_op(y, val, cpu);
    7
}

#[inline]
fn apply_op(y: u8, val: u8, cpu: &mut CpuState) {
    match y {
        0 => add(val, false, cpu), // ADD A, val
        1 => add(val, true, cpu),  // ADC A, val
        2 => sub(val, false, cpu), // SUB val
        3 => sub(val, true, cpu),  // SBC A, val
        4 => and(val, cpu),        // AND val
        5 => xor(val, cpu),        // XOR val
        6 => or(val, cpu),         // OR val
        7 => cp(val, cpu),         // CP val
        _ => unreachable!(),
    }
}

#[inline]
pub fn read_operand<B: Bus>(z: u8, cpu: &mut CpuState, bus: &mut B) -> (u8, u32) {
    match z {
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
fn add(val: u8, with_carry: bool, cpu: &mut CpuState) {
    let a = cpu.regs.main.af.high();
    let carry_in = u8::from(with_carry && cpu.regs.flag(Flag::Carry));

    let sum16 = (a as u16) + (val as u16) + (carry_in as u16);
    let result = sum16 as u8;

    let sign = result & 0x80;
    let zero = if result == 0 { 0x40 } else { 0 };
    let xy = result & 0x28;
    let half_carry = if ((a ^ val ^ result) & 0x10) != 0 {
        0x10
    } else {
        0
    };
    let overflow = if ((!(a ^ val) & (a ^ result)) & 0x80) != 0 {
        0x04
    } else {
        0
    };
    let carry = if sum16 > 0xFF { 0x01 } else { 0 };

    cpu.regs.main.af.set_high(result);
    cpu.regs
        .main
        .af
        .set_low(sign | zero | xy | half_carry | overflow | carry);
}

#[inline]
fn sub(val: u8, with_carry: bool, cpu: &mut CpuState) {
    let a = cpu.regs.main.af.high();
    let carry_in = u8::from(with_carry && cpu.regs.flag(Flag::Carry));

    let diff16 = (a as u16)
        .wrapping_sub(val as u16)
        .wrapping_sub(carry_in as u16);
    let result = diff16 as u8;

    let sign = result & 0x80;
    let zero = if result == 0 { 0x40 } else { 0 };
    let xy = result & 0x28;
    let half_carry = if ((a ^ val ^ result) & 0x10) != 0 {
        0x10
    } else {
        0
    };
    let overflow = if (((a ^ val) & (a ^ result)) & 0x80) != 0 {
        0x04
    } else {
        0
    };
    let carry = if diff16 > 0xFF { 0x01 } else { 0 };

    cpu.regs.main.af.set_high(result);

    cpu.regs
        .main
        .af
        .set_low(sign | zero | xy | half_carry | overflow | 0x02 | carry);
}

#[inline]
fn and(val: u8, cpu: &mut CpuState) {
    let result = cpu.regs.main.af.high() & val;
    cpu.regs.main.af.set_high(result);

    let sign = result & 0x80;
    let zero = if result == 0 { 0x40 } else { 0 };
    let xy = result & 0x28;
    let parity = if result.count_ones() % 2 == 0 {
        0x04
    } else {
        0
    };

    cpu.regs.main.af.set_low(sign | zero | xy | 0x10 | parity);
}

#[inline]
pub fn xor(val: u8, cpu: &mut CpuState) {
    let result = cpu.regs.main.af.high() ^ val;
    cpu.regs.main.af.set_high(result);

    let sign = result & 0x80;
    let zero = if result == 0 { 0x40 } else { 0 };
    let xy = result & 0x28;

    let parity = if result.count_ones() % 2 == 0 {
        0x04
    } else {
        0
    };

    cpu.regs.main.af.set_low(sign | zero | xy | parity);
}

#[inline]
fn or(val: u8, cpu: &mut CpuState) {
    let result = cpu.regs.main.af.high() | val;
    cpu.regs.main.af.set_high(result);

    let sign = result & 0x80;
    let zero = if result == 0 { 0x40 } else { 0 };
    let xy = result & 0x28;
    let parity = if result.count_ones() % 2 == 0 {
        0x04
    } else {
        0
    };

    cpu.regs.main.af.set_low(sign | zero | xy | parity);
}

#[inline]
fn cp(val: u8, cpu: &mut CpuState) {
    let a = cpu.regs.main.af.high();
    let diff16 = (a as u16).wrapping_sub(val as u16);
    let result = diff16 as u8;

    let sign = result & 0x80;
    let zero = if result == 0 { 0x40 } else { 0 };
    let xy = val & 0x28;
    let half_carry = if ((a ^ val ^ result) & 0x10) != 0 {
        0x10
    } else {
        0
    };
    let overflow = if (((a ^ val) & (a ^ result)) & 0x80) != 0 {
        0x04
    } else {
        0
    };
    let carry = if diff16 > 0xFF { 0x01 } else { 0 };

    cpu.regs
        .main
        .af
        .set_low(sign | zero | xy | half_carry | overflow | 0x02 | carry);
}

#[inline]
pub fn inc_r<B: Bus>(y: u8, cpu: &mut CpuState, bus: &mut B) -> u32 {
    let (old, _) = read_reg_or_hl(y, cpu, bus);
    let result = old.wrapping_add(1);
    write_reg_or_hl(y, result, cpu, bus);

    let sign = result & 0x80;
    let zero = if result == 0 { 0x40 } else { 0 };
    let xy = result & 0x28;
    let half_carry = if (result & 0x0F) == 0x00 { 0x10 } else { 0 };
    let overflow = if old == 0x7F { 0x04 } else { 0 };
    let carry = cpu.regs.main.af.low() & 0x01;

    cpu.regs
        .main
        .af
        .set_low(sign | zero | xy | half_carry | overflow | carry);

    if y == 6 { 11 } else { 4 }
}

#[inline]
pub fn dec_m<B: Bus>(y: u8, cpu: &mut CpuState, bus: &mut B) -> u32 {
    let (old, _) = read_reg_or_hl(y, cpu, bus);
    let result = old.wrapping_sub(1);
    write_reg_or_hl(y, result, cpu, bus);

    let sign = result & 0x80;
    let zero = if result == 0 { 0x40 } else { 0 };
    let xy = result & 0x28;
    let half_carry = if (old & 0x0F) == 0x00 { 0x10 } else { 0 };
    let overflow = if old == 0x80 { 0x04 } else { 0 };
    let sub = 0x02;
    let carry = cpu.regs.main.af.low() & 0x01;

    cpu.regs
        .main
        .af
        .set_low(sign | zero | xy | half_carry | overflow | sub | carry);

    if y == 6 { 11 } else { 4 }
}

#[inline]
pub fn alu_n<B: Bus>(y: u8, cpu: &mut CpuState, bus: &mut B) -> u32 {
    let n = cpu.fetch_byte(bus);
    apply_op(y, n, cpu);
    7
}

#[inline]
pub fn alu_ix_iy_d<B: Bus>(use_ix: bool, y: u8, cpu: &mut CpuState, bus: &mut B) -> u32 {
    let addr = indexed_addr(use_ix, cpu, bus);
    let val = bus.mem_read(addr);
    apply_op(y, val, cpu);
    19
}

#[inline]
pub fn inc_ix_iy_d<B: Bus>(use_ix: bool, cpu: &mut CpuState, bus: &mut B) -> u32 {
    let addr = indexed_addr(use_ix, cpu, bus);
    let old = bus.mem_read(addr);
    let res = old.wrapping_add(1);
    bus.mem_write(addr, res);

    let carry = cpu.regs.main.af.low() & 0x01;
    let sign = res & 0x80;
    let zero = if res == 0 { 0x40 } else { 0 };
    let xy = res & 0x28;
    let half_carry = if (old & 0x0F) == 0x0F { 0x10 } else { 0 };
    let overflow = if old == 0x7F { 0x04 } else { 0 };

    cpu.regs
        .main
        .af
        .set_low(sign | zero | xy | half_carry | overflow | carry);

    23
}

#[inline]
pub fn dec_ix_iy_d<B: Bus>(use_ix: bool, cpu: &mut CpuState, bus: &mut B) -> u32 {
    let addr = indexed_addr(use_ix, cpu, bus);
    let old = bus.mem_read(addr);
    let res = old.wrapping_sub(1);
    bus.mem_write(addr, res);

    let carry = cpu.regs.main.af.low() & 0x01;
    let sign = res & 0x80;
    let zero = if res == 0 { 0x40 } else { 0 };
    let xy = res & 0x28;
    let half_carry = if (old & 0x0F) == 0x00 { 0x10 } else { 0 };
    let overflow = if old == 0x80 { 0x04 } else { 0 };

    cpu.regs
        .main
        .af
        .set_low(sign | zero | xy | half_carry | overflow | 0x02 | carry);

    23
}

#[inline]
pub fn alu_ix_iy_hl(use_ix: bool, y: u8, z: u8, cpu: &mut CpuState) -> u32 {
    let reg_val = if use_ix {
        cpu.regs.ix.read()
    } else {
        cpu.regs.iy.read()
    };

    let val = match z {
        4 => (reg_val >> 8) as u8, // IXH or IYH
        5 => reg_val as u8,        // IXL or IYL
        _ => unreachable!(),
    };

    apply_op(y, val, cpu);
    8
}

#[inline]
pub fn inc_ix_iy_hl(use_ix: bool, y: u8, cpu: &mut CpuState) -> u32 {
    let reg_val = if use_ix {
        cpu.regs.ix.read()
    } else {
        cpu.regs.iy.read()
    };

    let old = match y {
        4 => (reg_val >> 8) as u8, // IXH / IYH
        5 => reg_val as u8,        // IXL / IYL
        _ => unreachable!(),
    };

    let result = old.wrapping_add(1);

    let new_reg = match y {
        4 => (reg_val & 0x00FF) | ((result as u16) << 8),
        5 => (reg_val & 0xFF00) | (result as u16),
        _ => unreachable!(),
    };

    if use_ix {
        cpu.regs.ix.write(new_reg);
    } else {
        cpu.regs.iy.write(new_reg);
    }

    let sign = result & 0x80;
    let zero = if result == 0 { 0x40 } else { 0 };
    let xy = result & 0x28;
    let half_carry = if (result & 0x0F) == 0x00 { 0x10 } else { 0 };
    let overflow = if old == 0x7F { 0x04 } else { 0 };
    let carry = cpu.regs.main.af.low() & 0x01; // C preserved

    cpu.regs
        .main
        .af
        .set_low(sign | zero | xy | half_carry | overflow | carry);

    8
}

#[inline]
pub fn dec_ix_iy_hl(use_ix: bool, y: u8, cpu: &mut CpuState) -> u32 {
    let reg_val = if use_ix {
        cpu.regs.ix.read()
    } else {
        cpu.regs.iy.read()
    };

    let old = match y {
        4 => (reg_val >> 8) as u8, // IXH / IYH
        5 => reg_val as u8,        // IXL / IYL
        _ => unreachable!(),
    };

    let result = old.wrapping_sub(1);

    let new_reg = match y {
        4 => (reg_val & 0x00FF) | ((result as u16) << 8),
        5 => (reg_val & 0xFF00) | (result as u16),
        _ => unreachable!(),
    };

    if use_ix {
        cpu.regs.ix.write(new_reg);
    } else {
        cpu.regs.iy.write(new_reg);
    }

    let sign = result & 0x80;
    let zero = if result == 0 { 0x40 } else { 0 };
    let xy = result & 0x28;
    let half_carry = if (old & 0x0F) == 0x00 { 0x10 } else { 0 };
    let overflow = if old == 0x80 { 0x04 } else { 0 };
    let sub = 0x02; // N flag set
    let carry = cpu.regs.main.af.low() & 0x01; // C preserved

    cpu.regs
        .main
        .af
        .set_low(sign | zero | xy | half_carry | overflow | sub | carry);

    8
}
