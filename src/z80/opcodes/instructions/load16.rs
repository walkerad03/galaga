use crate::{
    hardware::traits::Bus,
    z80::{CpuState, registers::Register},
};

#[inline]
pub fn ld_rp_nn<B: Bus>(p: u8, cpu: &mut CpuState, bus: &mut B) -> u32 {
    let val = cpu.fetch_word(bus);
    match p {
        0 => cpu.regs.main.bc.write(val), // 0x01: LD BC, nn
        1 => cpu.regs.main.de.write(val), // 0x11: LD DE, nn
        2 => cpu.regs.main.hl.write(val), // 0x21: LD HL, nn
        3 => cpu.regs.sp.write(val),      // 0x31: LD SP, nn
        _ => unreachable!(),
    }
    10
}

#[inline]
pub fn ld_nn_hl<B: Bus>(cpu: &mut CpuState, bus: &mut B) -> u32 {
    let addr = cpu.fetch_word(bus);
    let hl = cpu.regs.main.hl.read();
    bus.mem_write(addr, hl as u8);
    bus.mem_write(addr.wrapping_add(1), (hl >> 8) as u8);
    16
}

#[inline]
pub fn ld_hl_nn<B: Bus>(cpu: &mut CpuState, bus: &mut B) -> u32 {
    let addr = cpu.fetch_word(bus);
    let lo = bus.mem_read(addr) as u16;
    let hi = bus.mem_read(addr.wrapping_add(1)) as u16;
    cpu.regs.main.hl.write((hi << 8) | lo);
    16
}

#[inline]
pub fn pop_qq<B: Bus>(p: u8, cpu: &mut CpuState, bus: &mut B) -> u32 {
    let sp = cpu.regs.sp.read();
    let lo = bus.mem_read(sp) as u16;
    let hi = bus.mem_read(sp.wrapping_add(1)) as u16;
    let val = (hi << 8) | lo;

    cpu.regs.sp.write(sp.wrapping_add(2));

    match p {
        0 => cpu.regs.main.bc.write(val),
        1 => cpu.regs.main.de.write(val),
        2 => cpu.regs.main.hl.write(val),
        3 => cpu.regs.main.af.write(val),
        _ => unreachable!(),
    }

    10
}

#[inline]
pub fn ld_ix_iy_nn<B: Bus>(use_ix: bool, cpu: &mut CpuState, bus: &mut B) -> u32 {
    let val = cpu.fetch_word(bus);
    if use_ix {
        cpu.regs.ix.write(val);
    } else {
        cpu.regs.iy.write(val);
    }
    14
}

#[inline]
pub fn push_ix_iy<B: Bus>(use_ix: bool, cpu: &mut CpuState, bus: &mut B) -> u32 {
    let val = if use_ix {
        cpu.regs.ix.read()
    } else {
        cpu.regs.iy.read()
    };

    let sp = cpu.regs.sp.read().wrapping_sub(2);
    cpu.regs.sp.write(sp);
    bus.mem_write(sp, val as u8);
    bus.mem_write(sp.wrapping_add(1), (val >> 8) as u8);

    15
}

#[inline]
pub fn pop_ix_iy<B: Bus>(use_ix: bool, cpu: &mut CpuState, bus: &mut B) -> u32 {
    let sp = cpu.regs.sp.read();
    let lo = bus.mem_read(sp) as u16;
    let hi = bus.mem_read(sp.wrapping_add(1)) as u16;
    let val = (hi << 8) | lo;

    cpu.regs.sp.write(sp.wrapping_add(2));

    if use_ix {
        cpu.regs.ix.write(val);
    } else {
        cpu.regs.iy.write(val);
    }

    14
}

#[inline]
pub fn push_qq<B: Bus>(p: u8, cpu: &mut CpuState, bus: &mut B) -> u32 {
    let val = match p {
        0 => cpu.regs.main.bc.read(),
        1 => cpu.regs.main.de.read(),
        2 => cpu.regs.main.hl.read(),
        3 => cpu.regs.main.af.read(),
        _ => unreachable!(),
    };

    let sp = cpu.regs.sp.read().wrapping_sub(2);
    cpu.regs.sp.write(sp);
    bus.mem_write(sp, val as u8);
    bus.mem_write(sp.wrapping_add(1), (val >> 8) as u8);

    11
}

#[inline]
pub fn ld_nn_rp<B: Bus>(p: u8, cpu: &mut CpuState, bus: &mut B) -> u32 {
    let addr = cpu.fetch_word(bus);
    let val = match p {
        0 => cpu.regs.main.bc.read(),
        1 => cpu.regs.main.de.read(),
        2 => cpu.regs.main.hl.read(),
        3 => cpu.regs.sp.read(),
        _ => unreachable!(),
    };

    bus.mem_write(addr, val as u8);
    bus.mem_write(addr.wrapping_add(1), (val >> 8) as u8);
    20
}

#[inline]
pub fn ld_rp_nn_ind<B: Bus>(p: u8, cpu: &mut CpuState, bus: &mut B) -> u32 {
    let addr = cpu.fetch_word(bus);
    let lo = bus.mem_read(addr) as u16;
    let hi = bus.mem_read(addr.wrapping_add(1)) as u16;
    let val = (hi << 8) | lo;

    match p {
        0 => cpu.regs.main.bc.write(val),
        1 => cpu.regs.main.de.write(val),
        2 => cpu.regs.main.hl.write(val),
        3 => cpu.regs.sp.write(val),
        _ => unreachable!(),
    }
    20
}

#[inline]
pub fn ld_sp_hl(cpu: &mut CpuState) -> u32 {
    let val = cpu.regs.main.hl.read();
    cpu.regs.sp.write(val);
    6
}

#[inline]
pub fn ld_ix_iy_nn_ind<B: Bus>(use_ix: bool, cpu: &mut CpuState, bus: &mut B) -> u32 {
    let addr = cpu.fetch_word(bus);
    let lo = bus.mem_read(addr) as u16;
    let hi = bus.mem_read(addr.wrapping_add(1)) as u16;
    let val = (hi << 8) | lo;

    if use_ix {
        cpu.regs.ix.write(val);
    } else {
        cpu.regs.iy.write(val);
    }
    20
}

#[inline]
pub fn ld_nn_ix_iy<B: Bus>(use_ix: bool, cpu: &mut CpuState, bus: &mut B) -> u32 {
    let addr = cpu.fetch_word(bus);
    let val = if use_ix {
        cpu.regs.ix.read()
    } else {
        cpu.regs.iy.read()
    };

    bus.mem_write(addr, val as u8);
    bus.mem_write(addr.wrapping_add(1), (val >> 8) as u8);
    20
}

#[inline]
pub fn ld_sp_ix_iy(use_ix: bool, cpu: &mut CpuState) -> u32 {
    let val = if use_ix {
        cpu.regs.ix.read()
    } else {
        cpu.regs.iy.read()
    };
    cpu.regs.sp.write(val);
    10
}
