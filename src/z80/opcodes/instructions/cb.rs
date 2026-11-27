use crate::{
    hardware::traits::Bus,
    z80::{CpuState, registers::Register},
};

#[inline]
fn parity_even(v: u8) -> bool {
    v.count_ones() % 2 == 0
}

pub fn execute_indexed_cb<B: Bus>(use_ix: bool, cpu: &mut CpuState, bus: &mut B) -> u32 {
    let base = if use_ix {
        cpu.regs.ix.read()
    } else {
        cpu.regs.iy.read()
    };
    let disp = cpu.fetch_byte(bus) as i8 as i16 as u16;
    let addr = base.wrapping_add(disp);

    let opcode = cpu.fetch_byte(bus);
    let x = opcode >> 6;
    let y = (opcode >> 3) & 0x07;
    let z = opcode & 0x07;

    let val = bus.mem_read(addr);

    match x {
        // Quadrant 0: RLC, RRC, RL, RR, SLA, SRA, SLL, SRL (IX+d)
        0 => {
            let (res, carry) = match y {
                0 => {
                    let c = val >> 7;
                    ((val << 1) | c, c)
                }
                1 => {
                    let c = val & 1;
                    ((val >> 1) | (c << 7), c)
                }
                2 => {
                    let old_c = cpu.regs.main.af.low() & 0x01;
                    let c = val >> 7;
                    ((val << 1) | old_c, c)
                }
                3 => {
                    let old_c = cpu.regs.main.af.low() & 0x01;
                    let c = val & 1;
                    ((val >> 1) | (old_c << 7), c)
                }
                4 => {
                    let c = val >> 7;
                    (val << 1, c)
                }
                5 => {
                    let c = val & 1;
                    ((val >> 1) | (val & 0x80), c)
                }
                6 => {
                    let c = val >> 7;
                    ((val << 1) | 0x01, c)
                }
                7 => {
                    let c = val & 1;
                    (val >> 1, c)
                }
                _ => unreachable!(),
            };

            bus.mem_write(addr, res);
            if z != 6 {
                write_reg_only(z, res, cpu);
            }

            let sign = res & 0x80;
            let zero = if res == 0 { 0x40 } else { 0 };
            let xy = res & 0x28;
            let pv = if parity_even(res) { 0x04 } else { 0 };
            cpu.regs.main.af.set_low(sign | zero | xy | pv | carry);

            23
        }

        // Quadrant 1: BIT y, (IX+d)
        1 => {
            let bit_set = (val & (1 << y)) != 0;
            let zero = if bit_set { 0 } else { 0x40 };
            let sign = if y == 7 && bit_set { 0x80 } else { 0 };
            let pv = if bit_set { 0 } else { 0x04 };
            let half_carry = 0x10;
            let carry = cpu.regs.main.af.low() & 0x01;
            // Undocumented: X/Y flags come from bits 5 and 3 of the HIGH byte of (IX + d)
            let xy = ((addr >> 8) as u8) & 0x28;

            cpu.regs
                .main
                .af
                .set_low(sign | zero | xy | half_carry | pv | carry);

            20
        }

        // Quadrant 2: RES y, (IX+d)
        2 => {
            let res = val & !(1 << y);
            bus.mem_write(addr, res);
            if z != 6 {
                write_reg_only(z, res, cpu);
            }
            23
        }

        // Quadrant 3: SET y, (IX+d)
        3 => {
            let res = val | (1 << y);
            bus.mem_write(addr, res);
            if z != 6 {
                write_reg_only(z, res, cpu);
            }
            23
        }

        _ => unreachable!(),
    }
}

#[inline]
fn write_reg_only(z: u8, val: u8, cpu: &mut CpuState) {
    match z {
        0 => cpu.regs.main.bc.set_high(val),
        1 => cpu.regs.main.bc.set_low(val),
        2 => cpu.regs.main.de.set_high(val),
        3 => cpu.regs.main.de.set_low(val),
        4 => cpu.regs.main.hl.set_high(val),
        5 => cpu.regs.main.hl.set_low(val),
        7 => cpu.regs.main.af.set_high(val),
        _ => {}
    }
}
