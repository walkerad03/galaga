#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum GalagaInput {
    Left,
    Right,
    Fire,
    Coin,
    Start1P,
    Start2P,
}

pub struct Namco51xx {
    mode: u8,
    read_idx: usize,
    param_bytes_remaining: u8,
    credits: u8,

    coin_prev: bool,
    start1_prev: bool,
    start2_prev: bool,
    coin_latched: bool,
    start1_latched: bool,
    start2_latched: bool,

    pub left: bool,
    pub right: bool,
    pub fire: bool,
    pub coin: bool,
    pub start1: bool,
    pub start2: bool,
}

impl Default for Namco51xx {
    fn default() -> Self {
        Self {
            mode: 0x00,
            read_idx: 0,
            param_bytes_remaining: 0,
            credits: 0,
            coin_prev: false,
            start1_prev: false,
            start2_prev: false,
            coin_latched: false,
            start1_latched: false,
            start2_latched: false,
            left: false,
            right: false,
            fire: false,
            coin: false,
            start1: false,
            start2: false,
        }
    }
}

impl Namco51xx {
    pub fn reset_read_index(&mut self) {
        self.read_idx = 0;
    }

    pub fn write_command(&mut self, data: u8) {
        if self.param_bytes_remaining > 0 {
            self.param_bytes_remaining -= 1;
            return;
        }

        let cmd = data & 0x07;
        self.mode = cmd;
        self.read_idx = 0;

        match cmd {
            0x02 => {
                // Command 0x02 (Set Coinage) consumes 4 parameter bytes
                self.param_bytes_remaining = 4;
            }
            0x04 => {
                // Command 0x04 clears the internal credit counter
                self.credits = 0;
            }
            _ => {}
        }
    }

    pub fn read_data(&mut self) -> u8 {
        if self.coin && !self.coin_prev {
            self.coin_latched = true;
        }
        self.coin_prev = self.coin;

        if self.start1 && !self.start1_prev {
            self.start1_latched = true;
        }
        self.start1_prev = self.start1;

        if self.start2 && !self.start2_prev {
            self.start2_latched = true;
        }
        self.start2_prev = self.start2;

        if self.coin_latched {
            self.coin_latched = false;
            if self.credits < 99 {
                self.credits += 1;
            }
        }

        // Byte 1 (IN0 + IN1) per Galaga `namco51` port map (active-low):
        // Bit 0: P1 Up
        // Bit 1: P1 Right
        // Bit 2: P1 Down
        // Bit 3: P1 Left
        // Bit 4: P1 Fire
        // Bit 5: P2 Fire (unused in 1P upright)
        // Bit 6: Start 1P  <-- 0x40 (active-low)
        // Bit 7: Start 2P  <-- 0x80 (active-low)
        let mut byte1 = 0xFFu8;
        if self.right {
            byte1 &= !(1 << 1);
        }
        if self.left {
            byte1 &= !(1 << 3);
        }
        if self.fire {
            byte1 &= !(1 << 4);
        }
        if self.start1 {
            byte1 &= !(1 << 6);
        }
        if self.start2 {
            byte1 &= !(1 << 7);
        }

        let out = match self.mode {
            // Mode 0x01 & 0x03: Standard Credit + Switch Polling (3-byte packet)
            0x01 | 0x03 => match self.read_idx {
                0 => {
                    // Consume 1 or 2 credits on Start 1P / Start 2P rising edge
                    if self.start1_latched && self.credits >= 1 {
                        self.start1_latched = false;
                        self.credits -= 1;
                    } else if self.start2_latched && self.credits >= 2 {
                        self.start2_latched = false;
                        self.credits -= 2;
                    } else {
                        self.start1_latched = false;
                        self.start2_latched = false;
                    }
                    ((self.credits / 10) << 4) | (self.credits % 10)
                }
                1 => byte1,
                _ => 0xFF, // Byte 2: P2 joystick (idle)
            },
            // Mode 0x05: Raw switch diagnostic read
            0x05 => match self.read_idx {
                0 => {
                    let mut sys = 0xFFu8;
                    if self.coin {
                        sys &= !(1 << 0);
                    }
                    if self.start1 {
                        sys &= !(1 << 2);
                    }
                    if self.start2 {
                        sys &= !(1 << 3);
                    }
                    sys
                }
                1 => byte1,
                _ => 0xFF,
            },
            // Mode 0x00 / pre-init: idle bus (0xFF)
            _ => 0xFF,
        };

        println!(
            "byte1: {:08b}    out: {:08b}    mode: {}    read_idx: {}",
            byte1, out, self.mode, self.read_idx
        );

        self.read_idx = (self.read_idx + 1) % 3;

        out
    }

    pub fn read_status(&self) -> u8 {
        0x10
    }
}
