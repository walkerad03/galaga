use crate::hardware::traits::Bus;
use crate::z80::CpuState;
use crate::z80::opcodes::instructions::{
    alu8, alu16, call_ret, cb, exchange, general, in_out, jump, load8, load16, rot_shift,
};

pub mod instructions;

pub struct Decoder;

impl Decoder {
    pub fn execute<B: Bus>(&mut self, opcode: u8, cpu: &mut CpuState, bus: &mut B) -> u32 {
        match opcode {
            0xCB => self.execute_cb(cpu, bus),
            0xED => self.execute_ed(cpu, bus),
            0xDD => self.execute_indexed(true, cpu, bus), // IX
            0xFD => self.execute_indexed(false, cpu, bus), // IY
            _ => self.execute_base(opcode, cpu, bus),
        }
    }

    fn execute_cb<B: Bus>(&mut self, cpu: &mut CpuState, bus: &mut B) -> u32 {
        let opcode = cpu.fetch_byte(bus);

        let x = opcode >> 6;
        let y = (opcode >> 3) & 0x07;
        let z = opcode & 0x07;
        let p = y >> 1 & 0x03;
        let q = y & 0x01;

        match (x, y, z, p, q) {
            (0, _, _, _, _) => rot_shift::rot_shift_r(y, z, cpu, bus),
            (1, _, _, _, _) => rot_shift::bit_y_r(y, z, cpu, bus),
            (2, _, _, _, _) => rot_shift::res_y_r(y, z, cpu, bus),
            (3, _, _, _, _) => rot_shift::set_y_r(y, z, cpu, bus),

            (_, _, _, _, _) => {
                println!(
                    "Unimplemented ED-Prefixed instruction: 0xCB 0x{opcode:02X} (x={x}, y={y}, z={z}, p={p}, q={q})"
                );
                0
            }
        }
    }

    fn execute_ed<B: Bus>(&mut self, cpu: &mut CpuState, bus: &mut B) -> u32 {
        let opcode = cpu.fetch_byte(bus);

        let x = opcode >> 6;
        let y = (opcode >> 3) & 0x07;
        let z = opcode & 0x07;
        let p = y >> 1 & 0x03;
        let q = y & 0x01;

        match (x, y, z, p, q) {
            (1, _, 0, _, _) => in_out::in_r_c(y, cpu, bus),
            (1, _, 1, _, _) => in_out::out_c_r(y, cpu, bus),
            (1, _, 2, _, 0) => alu16::sbc_hl_rp(p, cpu),
            (1, _, 2, _, 1) => alu16::adc_hl_rp(p, cpu),
            (1, _, 3, _, 0) => load16::ld_nn_rp(p, cpu, bus),
            (1, _, 3, _, 1) => load16::ld_rp_nn_ind(p, cpu, bus),
            (1, _, 4, _, _) => general::neg(cpu),
            (1, 1, 5, _, _) => call_ret::reti(cpu, bus),
            (1, _, 5, _, _) => call_ret::retn(cpu, bus),
            (1, _, 6, _, _) => general::im_mode(y, cpu),
            (1, 0, 7, _, _) => load8::ld_i_a(cpu),
            (1, 1, 7, _, _) => load8::ld_r_a(cpu),
            (1, 2, 7, _, _) => load8::ld_a_i(cpu),
            (1, 3, 7, _, _) => load8::ld_a_r(cpu),
            (1, 4, 7, _, _) => rot_shift::rrd(cpu, bus),
            (1, 5, 7, _, _) => rot_shift::rld(cpu, bus),

            (2, 4, 0, _, _) => exchange::ldi(cpu, bus),
            (2, 5, 0, _, _) => exchange::ldd(cpu, bus),
            (2, 6, 0, _, _) => exchange::ldir(cpu, bus),
            (2, 7, 0, _, _) => exchange::lddr(cpu, bus),
            (2, 4, 1, _, _) => exchange::cpi(cpu, bus),
            (2, 5, 1, _, _) => exchange::cpd(cpu, bus),
            (2, 6, 1, _, _) => exchange::cpir(cpu, bus),
            (2, 7, 1, _, _) => exchange::cpdr(cpu, bus),

            (2, 4, 2, _, _) => in_out::ini(cpu, bus),
            (2, 5, 2, _, _) => in_out::ind(cpu, bus),
            (2, 6, 2, _, _) => in_out::inir(cpu, bus),
            (2, 7, 2, _, _) => in_out::indr(cpu, bus),
            (2, 4, 3, _, _) => in_out::outi(cpu, bus),
            (2, 5, 3, _, _) => in_out::outd(cpu, bus),
            (2, 6, 3, _, _) => in_out::otir(cpu, bus),
            (2, 7, 3, _, _) => in_out::otdr(cpu, bus),

            (_, _, _, _, _) => 8,
        }
    }

    fn execute_indexed<B: Bus>(&mut self, use_ix: bool, cpu: &mut CpuState, bus: &mut B) -> u32 {
        let opcode = cpu.fetch_byte(bus);

        match opcode {
            0xCB => return cb::execute_indexed_cb(use_ix, cpu, bus),
            0xDD => return self.execute_indexed(true, cpu, bus) + 4,
            0xFD => return self.execute_indexed(false, cpu, bus) + 4,
            0xED => return self.execute_ed(cpu, bus) + 4,
            _ => {}
        }

        let x = opcode >> 6;
        let y = (opcode >> 3) & 0x07;
        let z = opcode & 0x07;
        let p = (y >> 1) & 0x03;
        let q = y & 0x01;

        match (x, y, z, p, q) {
            (0, _, 1, _, 1) => alu16::add_ix_iy_rp(use_ix, p, cpu),
            (0, 4, 1, 2, 0) => load16::ld_ix_iy_nn(use_ix, cpu, bus),
            (0, _, 2, 2, 0) => load16::ld_nn_ix_iy(use_ix, cpu, bus),
            (0, _, 2, 2, 1) => load16::ld_ix_iy_nn_ind(use_ix, cpu, bus),
            (0, _, 3, 2, q) => alu16::inc_dec_ix_iy(use_ix, q, cpu),
            (0, 4..=5, 4, _, _) => alu8::inc_ix_iy_hl(use_ix, y, cpu),
            (0, 6, 4, 3, 0) => alu8::inc_ix_iy_d(use_ix, cpu, bus),
            (0, 4..=5, 5, _, _) => alu8::dec_ix_iy_hl(use_ix, y, cpu),
            (0, 6, 5, 3, 0) => alu8::dec_ix_iy_d(use_ix, cpu, bus),
            (0, 4..=5, 6, _, _) => load8::ld_ix_iy_hl_n(use_ix, y, cpu, bus),
            (0, 6, 6, 3, 0) => load8::ld_ix_iy_d_n(use_ix, cpu, bus),

            (1, y, 6, _, _) if y != 6 => load8::ld_r_ix_iy_d(use_ix, y, cpu, bus),
            (1, 6, z, _, _) if z != 6 => load8::ld_ix_iy_d_r(use_ix, z, cpu, bus),
            (1, 6, 6, _, _) => {
                cpu.halted = true;
                4
            }
            (1, y, z, _, _) => load8::ld_ix_iy_r_r(use_ix, y, z, cpu),

            (2, y, 4..=5, _, _) => alu8::alu_ix_iy_hl(use_ix, y, z, cpu),
            (2, y, 6, _, _) => alu8::alu_ix_iy_d(use_ix, y, cpu, bus),
            (2, y, _, _, _) => alu8::execute(y, z, cpu, bus) + 4,

            (3, _, 1, 2, 1) => jump::jp_ix_iy(use_ix, cpu),
            (3, 3, 1, 3, 1) => load16::ld_sp_ix_iy(use_ix, cpu),
            (3, 4, 1, 2, 0) => load16::pop_ix_iy(use_ix, cpu, bus),
            (3, 4, 3, 2, 0) => exchange::ex_sp_ix_iy(use_ix, cpu, bus),
            (3, 4, 5, 2, 0) => load16::push_ix_iy(use_ix, cpu, bus),

            _ => self.execute_base(opcode, cpu, bus) + 4,
        }
    }

    fn execute_base<B: Bus>(&mut self, opcode: u8, cpu: &mut CpuState, bus: &mut B) -> u32 {
        let x = opcode >> 6;
        let y = (opcode >> 3) & 0x07;
        let z = opcode & 0x07;

        let p = y >> 1 & 0x03;
        let q = y & 0x01;

        match (x, y, z, p, q) {
            (0, 0, 0, _, _) => 4, // NOP
            (0, 1, 0, _, _) => exchange::ex_af_af(cpu),
            (0, 2, 0, _, _) => jump::djnz_e(cpu, bus),
            (0, 3, 0, _, _) => jump::jr_e(cpu, bus),
            (0, 4..=7, 0, _, _) => jump::jr_cc_d(y, cpu, bus),
            (0, _, 1, _, 0) => load16::ld_rp_nn(p, cpu, bus),
            (0, _, 1, _, 1) => alu16::add_hl_ss(p, cpu),

            (0, _, 2, 0, 0) => load8::ld_bc_a(cpu, bus),
            (0, _, 2, 1, 0) => load8::ld_de_a(cpu, bus),
            (0, _, 2, 2, 0) => load16::ld_nn_hl(cpu, bus),
            (0, _, 2, 3, 0) => load8::ld_nn_a(cpu, bus),
            (0, _, 2, 0, 1) => load8::ld_a_bc(cpu, bus),
            (0, _, 2, 1, 1) => load8::ld_a_de(cpu, bus),
            (0, _, 2, 2, 1) => load16::ld_hl_nn(cpu, bus),
            (0, _, 2, 3, 1) => load8::ld_a_nn(cpu, bus),

            (0, _, 3, _, _) => alu16::inc_dec_rp(p, q, cpu),

            (0, _, 4, _, _) => alu8::inc_r(y, cpu, bus),
            (0, _, 5, _, _) => alu8::dec_m(y, cpu, bus),
            (0, _, 6, _, _) => load8::ld_r_n(y, cpu, bus),

            (0, 0, 7, _, _) => rot_shift::rlca(cpu),
            (0, 1, 7, _, _) => rot_shift::rrca(cpu),
            (0, 2, 7, _, _) => rot_shift::rla(cpu),
            (0, 3, 7, _, _) => rot_shift::rra(cpu),
            (0, 4, 7, _, _) => general::daa(cpu),
            (0, 5, 7, _, _) => general::cpl(cpu),
            (0, 6, 7, _, _) => general::scf(cpu),
            (0, 7, 7, _, _) => general::ccf(cpu),

            (1, _, _, _, _) => load8::ld_r_r(y, z, cpu, bus),

            (2, _, _, _, _) => alu8::execute(y, z, cpu, bus),

            (3, _, 0, _, _) => call_ret::ret_cc(y, cpu, bus),

            (3, _, 1, 0, 1) => call_ret::ret(cpu, bus),
            (3, _, 1, 1, 1) => exchange::exx(cpu),
            (3, _, 1, 2, 1) => jump::jp_hl(cpu),
            (3, _, 1, 3, 1) => load16::ld_sp_hl(cpu),

            (3, 0, 3, _, _) => jump::jp_nn(cpu, bus),
            (3, 2, 3, _, _) => in_out::out_n_a(cpu, bus),
            (3, 3, 3, _, _) => in_out::in_a_n(cpu, bus),
            (3, 4, 3, _, _) => exchange::ex_sp_hl(cpu, bus),
            (3, 5, 3, _, _) => exchange::ex_de_hl(cpu),
            (3, 6, 3, _, _) => general::di(cpu),
            (3, 7, 3, _, _) => general::ei(cpu),

            (3, _, 1, _, 0) => load16::pop_qq(p, cpu, bus),
            (3, _, 2, _, _) => jump::jp_cc_nn(y, cpu, bus),
            (3, _, 4, _, _) => call_ret::call_cc_nn(y, cpu, bus),
            (3, _, 5, _, 0) => load16::push_qq(p, cpu, bus),
            (3, _, 5, 0, 1) => call_ret::call_nn(cpu, bus),
            (3, _, 6, _, _) => alu8::alu_n(y, cpu, bus),
            (3, _, 7, _, _) => call_ret::rst_p(y, cpu, bus),

            (_, _, _, _, _) => {
                println!(
                    "Unimplemented base instruction: 0x{opcode:02X} (x={x}, y={y}, z={z}, p={p}, q={q})"
                );
                0
            }
        }
    }
}
