use crate::z80::opcodes::instructions::tables::{read_reg_or_hl, write_reg_or_hl};
use crate::{
    hardware::traits::Bus,
    z80::{CpuState, registers::Register},
};

#[inline]
pub fn ld_r_n<B: Bus>(y: u8, cpu: &mut CpuState, bus: &mut B) -> u32 {
    let pc = cpu.regs.pc.read();
    let n = bus.mem_read(pc);
    cpu.regs.pc.write(pc.wrapping_add(1));

    match y {
        0 => cpu.regs.main.bc.set_high(n), // LD B, n (0x06)
        1 => cpu.regs.main.bc.set_low(n),  // LD C, n (0x0E)
        2 => cpu.regs.main.de.set_high(n), // LD D, n (0x16)
        3 => cpu.regs.main.de.set_low(n),  // LD E, n (0x1E)
        4 => cpu.regs.main.hl.set_high(n), // LD H, n (0x26)
        5 => cpu.regs.main.hl.set_low(n),  // LD L, n (0x2E)
        6 => {
            let hl = cpu.regs.main.hl.read();
            bus.mem_write(hl, n);
            return 10;
        } // LD (HL), n (0x36)
        7 => cpu.regs.main.af.set_high(n), // LD A, n (0x3E)
        _ => unreachable!(),
    }
    7
}

#[inline]
pub fn ld_r_r<B: Bus>(y: u8, z: u8, cpu: &mut CpuState, bus: &mut B) -> u32 {
    if y == 6 && z == 6 {
        // 0x76: HALT
        cpu.halted = true;
        return 4;
    }

    let (val, read_cycles) = read_reg_or_hl(z, cpu, bus);
    let write_cycles = write_reg_or_hl(y, val, cpu, bus);

    if read_cycles == 7 || write_cycles == 7 {
        7
    } else {
        4
    }
}

#[inline]
pub fn ld_i_a(cpu: &mut CpuState) -> u32 {
    let a = cpu.regs.main.af.high();
    cpu.regs.i.write(a);
    9
}

#[inline]
pub fn ld_bc_a<B: Bus>(cpu: &mut CpuState, bus: &mut B) -> u32 {
    let addr = cpu.regs.main.bc.read();
    let a = cpu.regs.main.af.high();
    bus.mem_write(addr, a);
    7
}

#[inline]
pub fn ld_de_a<B: Bus>(cpu: &mut CpuState, bus: &mut B) -> u32 {
    let addr = cpu.regs.main.de.read();
    let a = cpu.regs.main.af.high();
    bus.mem_write(addr, a);
    7
}

#[inline]
pub fn ld_nn_a<B: Bus>(cpu: &mut CpuState, bus: &mut B) -> u32 {
    let addr = cpu.fetch_word(bus);
    let a = cpu.regs.main.af.high();
    bus.mem_write(addr, a);
    13
}

#[inline]
pub fn ld_a_bc<B: Bus>(cpu: &mut CpuState, bus: &mut B) -> u32 {
    let addr = cpu.regs.main.bc.read();
    let val = bus.mem_read(addr);
    cpu.regs.main.af.set_high(val);
    7
}

#[inline]
pub fn ld_a_de<B: Bus>(cpu: &mut CpuState, bus: &mut B) -> u32 {
    let addr = cpu.regs.main.de.read();
    let val = bus.mem_read(addr);
    cpu.regs.main.af.set_high(val);
    7
}

#[inline]
pub fn ld_a_nn<B: Bus>(cpu: &mut CpuState, bus: &mut B) -> u32 {
    let addr = cpu.fetch_word(bus);
    let val = bus.mem_read(addr);
    cpu.regs.main.af.set_high(val);
    13
}

#[inline]
pub fn indexed_addr<B: Bus>(use_ix: bool, cpu: &mut CpuState, bus: &mut B) -> u16 {
    let base = if use_ix {
        cpu.regs.ix.read()
    } else {
        cpu.regs.iy.read()
    };
    let disp = cpu.fetch_byte(bus) as i8 as i16 as u16;
    base.wrapping_add(disp)
}

#[inline]
pub fn ld_ix_iy_d_r<B: Bus>(use_ix: bool, z: u8, cpu: &mut CpuState, bus: &mut B) -> u32 {
    let addr = indexed_addr(use_ix, cpu, bus);
    let val = match z {
        0 => cpu.regs.main.bc.high(),
        1 => cpu.regs.main.bc.low(),
        2 => cpu.regs.main.de.high(),
        3 => cpu.regs.main.de.low(),
        4 => cpu.regs.main.hl.high(),
        5 => cpu.regs.main.hl.low(),
        7 => cpu.regs.main.af.high(),
        _ => unreachable!(),
    };
    bus.mem_write(addr, val);
    19
}

#[inline]
pub fn ld_r_ix_iy_d<B: Bus>(use_ix: bool, y: u8, cpu: &mut CpuState, bus: &mut B) -> u32 {
    let addr = indexed_addr(use_ix, cpu, bus);
    let val = bus.mem_read(addr);

    match y {
        0 => cpu.regs.main.bc.set_high(val),
        1 => cpu.regs.main.bc.set_low(val),
        2 => cpu.regs.main.de.set_high(val),
        3 => cpu.regs.main.de.set_low(val),
        4 => cpu.regs.main.hl.set_high(val),
        5 => cpu.regs.main.hl.set_low(val),
        7 => cpu.regs.main.af.set_high(val),
        _ => unreachable!(),
    }

    19
}

#[inline]
pub fn ld_ix_iy_d_n<B: Bus>(use_ix: bool, cpu: &mut CpuState, bus: &mut B) -> u32 {
    let addr = indexed_addr(use_ix, cpu, bus);
    let val = cpu.fetch_byte(bus);
    bus.mem_write(addr, val);
    19
}

#[inline]
pub fn ld_ix_iy_hl_n<B: Bus>(use_ix: bool, y: u8, cpu: &mut CpuState, bus: &mut B) -> u32 {
    let n = cpu.fetch_byte(bus);
    let reg_val = if use_ix {
        cpu.regs.ix.read()
    } else {
        cpu.regs.iy.read()
    };

    let new_reg = match y {
        4 => (reg_val & 0x00FF) | ((n as u16) << 8), // IXH / IYH
        5 => (reg_val & 0xFF00) | (n as u16),        // IXL / IYL
        _ => unreachable!(),
    };

    if use_ix {
        cpu.regs.ix.write(new_reg);
    } else {
        cpu.regs.iy.write(new_reg);
    }

    11 // 4 prefix + 7 (fetch opcode + fetch n)
}

#[inline]
pub fn ld_ix_iy_r_r(use_ix: bool, y: u8, z: u8, cpu: &mut CpuState) -> u32 {
    let val = match z {
        0 => cpu.regs.main.bc.high(),
        1 => cpu.regs.main.bc.low(),
        2 => cpu.regs.main.de.high(),
        3 => cpu.regs.main.de.low(),
        4 => {
            let reg = if use_ix {
                cpu.regs.ix.read()
            } else {
                cpu.regs.iy.read()
            };
            (reg >> 8) as u8 // IXH / IYH
        }
        5 => {
            let reg = if use_ix {
                cpu.regs.ix.read()
            } else {
                cpu.regs.iy.read()
            };
            reg as u8 // IXL / IYL
        }
        7 => cpu.regs.main.af.high(),
        _ => unreachable!(),
    };

    match y {
        0 => cpu.regs.main.bc.set_high(val),
        1 => cpu.regs.main.bc.set_low(val),
        2 => cpu.regs.main.de.set_high(val),
        3 => cpu.regs.main.de.set_low(val),
        4 => {
            let reg = if use_ix {
                &mut cpu.regs.ix
            } else {
                &mut cpu.regs.iy
            };
            let old = reg.read();
            reg.write((old & 0x00FF) | ((val as u16) << 8)); // Write IXH / IYH
        }
        5 => {
            let reg = if use_ix {
                &mut cpu.regs.ix
            } else {
                &mut cpu.regs.iy
            };
            let old = reg.read();
            reg.write((old & 0xFF00) | (val as u16)); // Write IXL / IYL
        }
        7 => cpu.regs.main.af.set_high(val),
        _ => unreachable!(),
    }

    8 // 4 prefix + 4 op
}

#[inline]
pub fn ld_a_r(cpu: &mut CpuState) -> u32 {
    let r = cpu.regs.r.read();
    cpu.regs.main.af.set_high(r);

    let mut f = cpu.regs.main.af.low() & 0x01;
    f |= r & 0xA8;
    if r == 0 {
        f |= 0x40;
    }
    if cpu.iff2 {
        f |= 0x04;
    }

    cpu.regs.main.af.set_low(f);
    9
}

#[inline]
pub fn ld_r_a(cpu: &mut CpuState) -> u32 {
    let a = cpu.regs.main.af.high();
    cpu.regs.r.write(a);
    9
}

#[inline]
pub fn ld_a_i(cpu: &mut CpuState) -> u32 {
    let i = cpu.regs.i.read();
    cpu.regs.main.af.set_high(i);

    let mut f = cpu.regs.main.af.low() & 0x01;
    f |= i & 0xA8;
    if i == 0 {
        f |= 0x40;
    }
    if cpu.iff2 {
        f |= 0x04;
    }

    cpu.regs.main.af.set_low(f);
    9
}
