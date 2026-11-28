use std::cell::RefCell;
use std::{fs, io};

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

const NVRAM_OFFSET: usize = 0x0A20;
const NVRAM_LEN: usize = 0x0030;

fn nvram_path() -> std::path::PathBuf {
    std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(|dir| dir.join("galaga.nv")))
        .unwrap_or_else(|| std::path::PathBuf::from("galaga.nv"))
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
    io_51xx: RefCell<Namco51xx>,
    pub ctrl_06xx: u8,
    pub cpu1_nmi_countdown: Option<u32>,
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
            dip_a: 0xF7,
            dip_b: 0x97,
            sound: S::new(&roms.sound_prom, sample_rate),
            io_51xx: RefCell::new(Namco51xx::default()),
            ctrl_06xx: 0,
            cpu1_nmi_countdown: None,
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

    pub fn save_nvram(&self) -> io::Result<()> {
        let path = nvram_path();
        let slice = &self.shared_ram[NVRAM_OFFSET..NVRAM_OFFSET + NVRAM_LEN];
        fs::write(path, slice)
    }

    pub fn load_nvram(&mut self) -> io::Result<()> {
        let path = nvram_path();
        let data = fs::read(path)?;
        if data.len() == NVRAM_LEN {
            self.shared_ram[NVRAM_OFFSET..NVRAM_OFFSET + NVRAM_LEN].copy_from_slice(&data);
        }
        Ok(())
    }
}

impl<S: Sound> Drop for GalagaBus<S> {
    fn drop(&mut self) {
        if let Err(e) = self.save_nvram() {
            eprintln!("Failed to save high scores: {e}");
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
                let dsw_b_bit = (self.dip_b >> bit) & 1; // Bit 0 = DSWB
                let dsw_a_bit = (self.dip_a >> bit) & 1; // Bit 1 = DSWA
                let in1_bit = 1; // Bit 2 = IN1 (0x6807 bit 2 = Service Switch: 1 = Off, 0 = Test Mode)
                (in1_bit << 2) | (dsw_a_bit << 1) | dsw_b_bit
            }

            // Namco 51XX / 54XX
            0x7000..=0x7003 => self.io_51xx.borrow_mut().read_data(),
            0x7100 => {
                // Bit 4 (0x10) = Ready when no NMI is pending; 0x00 while transfer is clocking
                if self.cpu1_nmi_countdown.is_some() {
                    0x00
                } else {
                    0x10
                }
            }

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
            0x6820 => {
                self.irq_enable[CpuId::Main as usize] = (byte & 1) != 0;
            }
            0x6821 => {
                self.irq_enable[CpuId::Sub as usize] = (byte & 1) != 0;
            }
            0x6822 => {
                // NMION: active low on hardware (0 = sound CPU NMI enabled, 1 = disabled)
                self.irq_enable[CpuId::Sound as usize] = (byte & 1) == 0;
            }
            0x6823 => {
                self.sub_cpus_reset = (byte & 1) == 0;
            }

            // Watchdog Reset
            0x6830 => {}

            // Namco 51XX / 54XX Commands
            0x7000 => {
                if (self.ctrl_06xx & 0xE0) == 0xE0 || (self.ctrl_06xx & 0x70) == 0x70 {
                    self.io_51xx.borrow_mut().write_command(byte);
                }
            }
            0x7100 => {
                self.ctrl_06xx = byte;
                if (byte & 0xF0) == 0xE0 || (byte & 0xF0) == 0x70 {
                    self.io_51xx.borrow_mut().reset_read_index();
                }
                if (byte & 0x0F) != 0 {
                    self.cpu1_nmi_countdown = Some(256);
                } else {
                    self.cpu1_nmi_countdown = None;
                }
            }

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
}
