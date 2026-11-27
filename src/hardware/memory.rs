use std::ops::RangeInclusive;

#[inline]
pub const fn addr_range(offset: u16, length: u16) -> RangeInclusive<u16> {
    offset..=(offset + length - 1)
}

pub struct Z80MemoryLayout;

impl Z80MemoryLayout {
    pub const GAME_ROM: RangeInclusive<u16> = addr_range(0x0000, 0x4000);
    pub const VRAM_CHARS: RangeInclusive<u16> = addr_range(0x4000, 0x0400);
    pub const VRAM_COLORS: RangeInclusive<u16> = addr_range(0x4400, 0x0400);
    pub const RAM: RangeInclusive<u16> = addr_range(0x4800, 0x07F0);
    pub const SPRITE_DATA: RangeInclusive<u16> = addr_range(0x4FF0, 0x0010);

    // Read-only memory-mapped ports
    pub const IN0_PORT: RangeInclusive<u16> = addr_range(0x5000, 0x0040); // joystick and coin slot
    pub const IN1_PORT: RangeInclusive<u16> = addr_range(0x5040, 0x0040); // joystick and start buttons
    pub const DIP_SWITCHES: RangeInclusive<u16> = addr_range(0x5080, 0x0040);

    // Write-only memory-mapped latches & regs
    pub const LATCH_BLOCK: RangeInclusive<u16> = addr_range(0x5000, 0x0040);
    pub const SOUND_REGISTERS: RangeInclusive<u16> = addr_range(0x5040, 0x0020);
    pub const SPRITE_COORDINATES: RangeInclusive<u16> = addr_range(0x5060, 0x0010);
    pub const WATCHDOG_RESET: RangeInclusive<u16> = addr_range(0x50C0, 0x0040);
}
