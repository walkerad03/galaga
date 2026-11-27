use std::cell::RefCell;

use crate::hardware::{
    input::{GalagaInput, Namco51xx},
    romset::GalagaRomSet,
    traits::{Bus, Sound},
};

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum CpuId {
    Main = 0,
    Sub = 1,
    Sound = 2,
}

pub struct GalagaBus<S: Sound> {
    rom_main: [u8; 0x4000],
    rom_sub: [u8; 0x1000],
    rom_sound: [u8; 0x1000],
    pub shared_ram: [u8; 0x2000],
    pub active_cpu: CpuId,
    pub irq_enable: [bool; 3],
    pub sub_cpus_reset: bool,
    pub starfield_regs: [u8; 8],
    pub dip_a: u8,
    pub dip_b: u8,
    pub sound: S,
    pending_irq: [Option<u8>; 3],
    io_51xx: RefCell<Namco51xx>,
}

impl<S: Sound> GalagaBus<S> {
    pub fn new(roms: &GalagaRomSet, sample_rate: u32) -> Self {
        let mut rom_main = [0xFF; 0x4000];
        rom_main.copy_from_slice(&roms.program_1[..0x4000]);

        let mut rom_sub = [0xFF; 0x1000];
        rom_sub.copy_from_slice(&roms.program_2[..0x1000]);

        let mut rom_sound = [0xFF; 0x1000];
        rom_sound.copy_from_slice(&roms.program_3[..0x1000]);

        Self {
            rom_main,
            rom_sub,
            rom_sound,
            shared_ram: [0; 0x2000],
            active_cpu: CpuId::Main,
            irq_enable: [false; 3],
            sub_cpus_reset: true,
            starfield_regs: [0; 8],
            dip_a: 0xFF,
            dip_b: 0xFF,
            sound: S::new(&roms.sound_prom, sample_rate),
            pending_irq: [None; 3],
            io_51xx: RefCell::new(Namco51xx::default()),
        }
    }

    pub fn set_input(&mut self, input: GalagaInput, pressed: bool) {
        let mut io = self.io_51xx.borrow_mut();
        match input {
            GalagaInput::Left => io.left = pressed,
            GalagaInput::Right => io.right = pressed,
            GalagaInput::Fire => io.fire = pressed,
            GalagaInput::Coin => io.coin = pressed,
            GalagaInput::Start1P => io.start1 = pressed,
            GalagaInput::Start2P => io.start2 = pressed,
        }
    }
}

impl<S: Sound> Bus for GalagaBus<S> {
    fn mem_read(&self, addr: u16) -> u8 {
        match addr {
            // CPU Rom
            0x0000..=0x0FFF => match self.active_cpu {
                CpuId::Main => self.rom_main[addr as usize],
                CpuId::Sub => self.rom_sub[addr as usize],
                CpuId::Sound => self.rom_sound[addr as usize],
            },
            0x1000..=0x3FFF => match self.active_cpu {
                CpuId::Main => self.rom_main[addr as usize],
                _ => 0xFF,
            },

            // DIP Switches
            0x6800..=0x6807 => {
                let bit = (addr & 0x07) as u8;
                let dsw_a_bit = (self.dip_a >> bit) & 1;
                let dsw_b_bit = (self.dip_b >> bit) & 1;
                (dsw_b_bit << 1) | dsw_a_bit
            }

            // Namco 51XX / 54XX
            0x7000 => self.io_51xx.borrow_mut().read_data(),
            0x7100 => 0x00,

            // Shared Video, Color, Work & Sprite RAM
            0x8000..=0x9FFF => self.shared_ram[(addr - 0x8000) as usize],

            _ => 0xFF,
        }
    }

    fn mem_write(&mut self, addr: u16, byte: u8) {
        match addr {
            // WSG Sound registers
            0x6800..=0x681F => {
                self.sound.write_register(addr - 0x6800, byte);
            }

            // Interrupt Enables & Sub-CPU Reset Latches
            0x6820 => self.irq_enable[CpuId::Main as usize] = (byte & 1) != 0,
            0x6821 => self.irq_enable[CpuId::Sub as usize] = (byte & 1) != 0,
            0x6822 => self.irq_enable[CpuId::Sound as usize] = (byte & 1) != 0,
            0x6823 => self.sub_cpus_reset = (byte & 1) == 0,

            // Watchdog Reset
            0x6830 => {}

            // Namco 51XX / 54XX Commands
            0x7000 => {
                // TODO
            }
            0x7100 => self.io_51xx.borrow_mut().write_command(byte),

            // Shared Video, Color, Work & Sprite RAM
            0x8000..=0x9FFF => {
                self.shared_ram[(addr - 0x8000) as usize] = byte;
            }

            0xA000..=0xA007 => {
                self.starfield_regs[(addr - 0xA000) as usize] = byte;
            }

            _ => {}
        }
    }

    fn io_read(&mut self, _port: u16) -> u8 {
        0xFF
    }

    fn io_write(&mut self, _port: u16, _byte: u8) {}

    fn poll_irq(&mut self) -> Option<u8> {
        self.pending_irq[self.active_cpu as usize].take()
    }
}

pub struct SoundWriteDrain<'a> {
    entries: &'a [(u16, u8)],
    index: usize,
}

impl Iterator for SoundWriteDrain<'_> {
    type Item = (u16, u8);

    #[inline]
    fn next(&mut self) -> Option<Self::Item> {
        if self.index < self.entries.len() {
            let item = self.entries[self.index];
            self.index += 1;
            Some(item)
        } else {
            None
        }
    }
}
