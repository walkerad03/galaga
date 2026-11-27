use crate::hardware::{memory::Z80MemoryLayout, traits::Bus};

pub struct GalagaBus {
    pub data: [u8; 0x8000],
    pub in0: u8,
    pub in1: u8,
    pub dip_switches: u8,
    pub irq_enabled: bool,
    pub sound_enabled: bool,
    pub flip_screen: bool,
    pub irq_vector: u8,

    sound_writes: [(u16, u8); 32],
    sound_write_count: usize,
}

impl GalagaBus {
    pub fn new(rom: &[u8]) -> Self {
        let mut data = [0u8; 0x8000];
        let len = rom.len().min(0x4000);
        data[..len].copy_from_slice(&rom[..len]);

        Self {
            data,
            in0: 0xFF,
            in1: 0xFF,
            dip_switches: 0xC9,
            irq_enabled: false,
            sound_enabled: false,
            flip_screen: false,
            irq_vector: 0,
            sound_writes: [(0, 0); 32],
            sound_write_count: 0,
        }
    }

    #[inline]
    pub fn drain_sound_writes(&mut self) -> SoundWriteDrain<'_> {
        let count = self.sound_write_count;
        self.sound_write_count = 0;
        SoundWriteDrain {
            entries: &self.sound_writes[..count],
            index: 0,
        }
    }

    #[inline]
    pub fn vram_chars(&self) -> &[u8] {
        &self.data[0x4000..0x4400]
    }

    #[inline]
    pub fn vram_colors(&self) -> &[u8] {
        &self.data[0x4400..0x4800]
    }

    #[inline]
    pub fn sprite_data(&self) -> &[u8] {
        &self.data[0x4FF0..0x5000]
    }

    #[inline]
    pub fn sprite_coords(&self) -> &[u8] {
        &self.data[0x5060..0x5070]
    }

    #[inline]
    pub fn set_in0(&mut self, bit: u8, pressed: bool) {
        if pressed {
            self.in0 &= !(1 << bit);
        } else {
            self.in0 |= 1 << bit;
        }
    }

    #[inline]
    pub fn set_in1(&mut self, bit: u8, pressed: bool) {
        if pressed {
            self.in1 &= !(1 << bit);
        } else {
            self.in1 |= 1 << bit;
        }
    }
}

impl Bus for GalagaBus {
    fn mem_read(&self, addr: u16) -> u8 {
        let masked = addr & 0x7FFF;
        match masked {
            a if Z80MemoryLayout::GAME_ROM.contains(&a)
                | Z80MemoryLayout::VRAM_CHARS.contains(&a)
                | Z80MemoryLayout::VRAM_COLORS.contains(&a)
                | Z80MemoryLayout::RAM.contains(&a)
                | Z80MemoryLayout::SPRITE_DATA.contains(&a) =>
            {
                self.data[masked as usize]
            }

            a if Z80MemoryLayout::IN0_PORT.contains(&a) => self.in0,
            a if Z80MemoryLayout::IN1_PORT.contains(&a) => self.in1,
            a if Z80MemoryLayout::DIP_SWITCHES.contains(&a) => self.dip_switches,
            _ => 0xFF,
        }
    }

    fn mem_write(&mut self, addr: u16, val: u8) {
        let masked = addr & 0x7FFF;

        match masked {
            a if Z80MemoryLayout::GAME_ROM.contains(&a) => {}

            a if Z80MemoryLayout::VRAM_CHARS.contains(&a)
                || Z80MemoryLayout::VRAM_COLORS.contains(&a)
                || Z80MemoryLayout::RAM.contains(&a)
                || Z80MemoryLayout::SPRITE_DATA.contains(&a)
                || Z80MemoryLayout::SPRITE_COORDINATES.contains(&a) =>
            {
                self.data[masked as usize] = val;
            }

            a if Z80MemoryLayout::LATCH_BLOCK.contains(&a) => {
                let bit = (val & 0x01) != 0;
                match masked & 0x0007 {
                    0 => self.irq_enabled = bit,
                    1 => self.sound_enabled = bit,
                    2 => { /* aux board enable */ }
                    3 => self.flip_screen = bit,
                    4 => { /* player 1 start light */ }
                    5 => { /* player 2 start light */ }
                    6 => { /* coin lockout */ }
                    7 => { /* coin counter */ }
                    _ => unreachable!(),
                }
            }

            a if Z80MemoryLayout::WATCHDOG_RESET.contains(&a) => {
                // Reset watchdog counter
            }

            a if Z80MemoryLayout::SOUND_REGISTERS.contains(&a) => {
                self.data[masked as usize] = val;
                let offset = masked - 0x5040;
                if self.sound_write_count < self.sound_writes.len() {
                    self.sound_writes[self.sound_write_count] = (offset, val);
                    self.sound_write_count += 1;
                }
            }

            _ => {}
        }
    }

    fn io_read(&mut self, _port: u16) -> u8 {
        0xFF
    }

    fn io_write(&mut self, port: u16, val: u8) {
        if (port & 0xFF) == 0 {
            self.irq_vector = val;
        }
    }

    fn poll_irq(&mut self) -> Option<u8> {
        if self.irq_enabled {
            Some(self.irq_vector)
        } else {
            None
        }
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
