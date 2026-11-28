use crate::{
    hardware::traits::Bus,
    z80::{CpuState, registers::Register},
};

#[inline]
pub fn ex_af_af(cpu: &mut CpuState) -> u32 {
    std::mem::swap(&mut cpu.regs.main.af, &mut cpu.regs.alt.af);
    4
}

#[inline]
pub fn exx(cpu: &mut CpuState) -> u32 {
    std::mem::swap(&mut cpu.regs.main.bc, &mut cpu.regs.alt.bc);
    std::mem::swap(&mut cpu.regs.main.de, &mut cpu.regs.alt.de);
    std::mem::swap(&mut cpu.regs.main.hl, &mut cpu.regs.alt.hl);
    4
}

#[inline]
pub fn ex_sp_hl<B: Bus>(cpu: &mut CpuState, bus: &mut B) -> u32 {
    let sp = cpu.regs.sp.read();
    let mem_lo = bus.mem_read(sp) as u16;
    let mem_hi = bus.mem_read(sp.wrapping_add(1)) as u16;
    let mem_val = (mem_hi << 8) | mem_lo;

    let hl = cpu.regs.main.hl.read();
    bus.mem_write(sp, hl as u8);
    bus.mem_write(sp.wrapping_add(1), (hl >> 8) as u8);
    cpu.regs.main.hl.write(mem_val);

    19
}

#[inline]
pub fn ex_de_hl(cpu: &mut CpuState) -> u32 {
    std::mem::swap(&mut cpu.regs.main.de, &mut cpu.regs.main.hl);
    4
}

#[inline]
fn compare_step<B: Bus>(inc: bool, cpu: &mut CpuState, bus: &B) -> (bool, bool) {
    let a = cpu.regs.main.af.high();
    let hl = cpu.regs.main.hl.read();
    let bc = cpu.regs.main.bc.read();

    let val = bus.mem_read(hl);
    let diff = a.wrapping_sub(val);

    let next_hl = if inc {
        hl.wrapping_add(1)
    } else {
        hl.wrapping_sub(1)
    };
    let next_bc = bc.wrapping_sub(1);

    cpu.regs.main.hl.write(next_hl);
    cpu.regs.main.bc.write(next_bc);

    let carry = cpu.regs.main.af.low() & 0x01;
    let half_borrow = (a & 0x0F) < (val & 0x0F);

    let sign = diff & 0x80;
    let zero = if diff == 0 { 0x40 } else { 0 };
    let half_carry = if half_borrow { 0x10 } else { 0 };
    let pv = if next_bc != 0 { 0x04 } else { 0 };

    // Undocumented X/Y flags for CPI/CPD/CPIR/CPDR
    let n = diff.wrapping_sub(u8::from(half_borrow));
    let xy = (n & 0x08) | ((n & 0x02) << 4);

    cpu.regs
        .main
        .af
        .set_low(sign | zero | xy | half_carry | pv | 0x02 | carry);

    (next_bc != 0, diff == 0)
}

#[inline]
pub fn cpi<B: Bus>(cpu: &mut CpuState, bus: &B) -> u32 {
    compare_step(true, cpu, bus);
    16
}

#[inline]
pub fn cpd<B: Bus>(cpu: &mut CpuState, bus: &B) -> u32 {
    compare_step(false, cpu, bus);
    16
}

#[inline]
pub fn cpir<B: Bus>(cpu: &mut CpuState, bus: &B) -> u32 {
    let (bc_nonzero, matched) = compare_step(true, cpu, bus);
    if bc_nonzero && !matched {
        let pc = cpu.regs.pc.read().wrapping_sub(2);
        cpu.regs.pc.write(pc);
        21
    } else {
        16
    }
}

#[inline]
pub fn cpdr<B: Bus>(cpu: &mut CpuState, bus: &B) -> u32 {
    let (bc_nonzero, matched) = compare_step(false, cpu, bus);
    if bc_nonzero && !matched {
        let pc = cpu.regs.pc.read().wrapping_sub(2);
        cpu.regs.pc.write(pc);
        21
    } else {
        16
    }
}

#[inline]
fn ld_block_step<B: Bus>(inc: bool, cpu: &mut CpuState, bus: &mut B) -> bool {
    let hl = cpu.regs.main.hl.read();
    let de = cpu.regs.main.de.read();
    let bc = cpu.regs.main.bc.read();

    let val = bus.mem_read(hl);
    bus.mem_write(de, val);

    if inc {
        cpu.regs.main.hl.write(hl.wrapping_add(1));
        cpu.regs.main.de.write(de.wrapping_add(1));
    } else {
        cpu.regs.main.hl.write(hl.wrapping_sub(1));
        cpu.regs.main.de.write(de.wrapping_sub(1));
    }

    let next_bc = bc.wrapping_sub(1);
    cpu.regs.main.bc.write(next_bc);

    let not_done = next_bc != 0;

    // Preserve S (0x80), Z (0x40), C (0x01); clear H (0x10) and N (0x02)
    let preserved = cpu.regs.main.af.low() & 0xC1;
    let pv = if not_done { 0x04 } else { 0 };
    let n = cpu.regs.main.af.high().wrapping_add(val);
    let xy = (n & 0x08) | ((n & 0x02) << 4);

    cpu.regs.main.af.set_low(preserved | xy | pv);

    not_done
}

#[inline]
pub fn ldi<B: Bus>(cpu: &mut CpuState, bus: &mut B) -> u32 {
    ld_block_step(true, cpu, bus);
    16
}

/// ED Quadrant 2, y = 5, z = 0: `LDD` (opcode 0xED 0xA8)
#[inline]
pub fn ldd<B: Bus>(cpu: &mut CpuState, bus: &mut B) -> u32 {
    ld_block_step(false, cpu, bus);
    16
}

#[inline]
pub fn ldir<B: Bus>(cpu: &mut CpuState, bus: &mut B) -> u32 {
    if ld_block_step(true, cpu, bus) {
        let pc = cpu.regs.pc.read();
        cpu.regs.pc.write(pc.wrapping_sub(2));
        21
    } else {
        16
    }
}

/// ED Quadrant 2, y = 7, z = 0: `LDDR` (opcode 0xED 0xB8)
#[inline]
pub fn lddr<B: Bus>(cpu: &mut CpuState, bus: &mut B) -> u32 {
    if ld_block_step(false, cpu, bus) {
        let pc = cpu.regs.pc.read();
        cpu.regs.pc.write(pc.wrapping_sub(2));
        21
    } else {
        16
    }
}

#[inline]
pub fn ex_sp_ix_iy<B: Bus>(use_ix: bool, cpu: &mut CpuState, bus: &mut B) -> u32 {
    let sp = cpu.regs.sp.read();
    let lo = bus.mem_read(sp);
    let hi = bus.mem_read(sp.wrapping_add(1));
    let mem_val = u16::from_le_bytes([lo, hi]);

    let reg_val = if use_ix {
        cpu.regs.ix.read()
    } else {
        cpu.regs.iy.read()
    };

    let [new_lo, new_hi] = reg_val.to_le_bytes();
    bus.mem_write(sp, new_lo);
    bus.mem_write(sp.wrapping_add(1), new_hi);

    if use_ix {
        cpu.regs.ix.write(mem_val);
    } else {
        cpu.regs.iy.write(mem_val);
    }

    23
}
