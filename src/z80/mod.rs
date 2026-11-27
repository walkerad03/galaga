use crate::hardware::traits::{Bus, Cpu};
use crate::z80::opcodes::Decoder;
use crate::z80::registers::Register;

pub mod debugger;
mod opcodes;
pub mod registers;

pub struct CpuState {
    pub regs: registers::Registers,
    pub halted: bool,
    pub iff1: bool,
    pub iff2: bool,
    pub im: u8, // Interrupt mode
    pub pending_interrupt: Option<u8>,
}

impl CpuState {
    pub fn new() -> Self {
        Self {
            regs: registers::Registers::new(),
            halted: false,
            iff1: false,
            iff2: false,
            im: 1,
            pending_interrupt: None,
        }
    }

    #[inline]
    pub fn fetch_byte<B: Bus>(&mut self, bus: &mut B) -> u8 {
        let pc = self.regs.pc.read();
        let byte = bus.mem_read(pc);
        self.regs.pc.write(pc.wrapping_add(1));
        byte
    }

    #[inline]
    pub fn fetch_word<B: Bus>(&mut self, bus: &mut B) -> u16 {
        let lo = self.fetch_byte(bus) as u16;
        let hi = self.fetch_byte(bus) as u16;
        (hi << 8) | lo
    }
}

pub struct Z80 {
    decoder: Decoder,
    pub state: CpuState,
}

impl Z80 {
    pub fn new() -> Self {
        Self {
            decoder: Decoder,
            state: CpuState::new(),
        }
    }
}

impl Cpu for Z80 {
    fn step<B: Bus>(&mut self, bus: &mut B) -> u32 {
        let pc = self.state.regs.pc.read();

        let opcode = bus.mem_read(pc);
        self.state.regs.pc.write(pc.wrapping_add(1));

        match self.decoder.execute(opcode, &mut self.state, bus) {
            0 => {
                self.state.regs.pc.write(pc);
                0
            }
            cycles => cycles,
        }
    }

    fn interrupt<B: Bus>(&mut self, bus: &mut B, vector: u8) -> u32 {
        if !self.state.iff1 {
            return 0;
        }

        self.state.iff1 = false;
        self.state.iff2 = false;
        self.state.halted = false;

        let pc = self.state.regs.pc.read();
        let sp = self.state.regs.sp.read().wrapping_sub(2);
        self.state.regs.sp.write(sp);
        bus.mem_write(sp, pc as u8);
        bus.mem_write(sp.wrapping_add(1), (pc >> 8) as u8);

        match self.state.im {
            0 | 1 => {
                self.state.regs.pc.write(0x0038);
                13
            }
            2 => {
                let i = self.state.regs.i.read() as u16;
                let ptr = (i << 8) | (vector as u16);
                let lo = bus.mem_read(ptr) as u16;
                let hi = bus.mem_read(ptr.wrapping_add(1)) as u16;
                self.state.regs.pc.write((hi << 8) | lo);
                19
            }
            _ => unreachable!(),
        }
    }

    fn nmi<B: Bus>(&mut self, bus: &mut B) -> u32 {
        self.state.halted = false;
        self.state.iff2 = self.state.iff1;
        self.state.iff1 = false;

        let return_addr = self.state.regs.pc.read();
        let sp = self.state.regs.sp.read().wrapping_sub(2);

        self.state.regs.sp.write(sp);
        bus.mem_write(sp, return_addr as u8);
        bus.mem_write(sp.wrapping_add(1), (return_addr >> 8) as u8);

        self.state.regs.pc.write(0x0066);

        11
    }
}
