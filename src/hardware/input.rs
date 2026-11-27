#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum GalagaInput {
    Left,
    Right,
    Fire,
    Coin,
    Start1P,
    Start2P,
}

#[derive(Default)]
pub struct Namco51xx {
    last_cmd: u8,
    mode: u8,
    read_idx: usize,
    ignore_bytes: u8,
    credits: u8,

    coin_prev: bool,
    start1_prev: bool,
    start2_prev: bool,
    coin_pending: bool,
    start1_pending: bool,
    start2_pending: bool,

    pub left: bool,
    pub right: bool,
    pub fire: bool,
    pub coin: bool,
    pub start1: bool,
    pub start2: bool,
}

impl Namco51xx {
    pub fn reset_read_index(&mut self) {
        self.read_idx = 0;
    }

    pub fn write_command(&mut self, cmd: u8) {
        self.last_cmd = cmd;

        if self.ignore_bytes > 0 {
            self.ignore_bytes -= 1;
            return;
        }

        let op = cmd & 0x07;
        self.mode = op;
        self.read_idx = 0;

        match op {
            0x02 => self.ignore_bytes = 4, // 4 coinage setup bytes follow 0x02
            0x03 => {
                // Galaga sends 0x03 to consume 1 credit when a game starts
                if self.credits > 0 {
                    self.credits -= 1;
                }
            }
            0x04 => self.credits = 0, // Credit clear command
            _ => {}
        }
    }

    pub fn read_data(&mut self) -> u8 {
        if self.coin && !self.coin_prev {
            self.coin_pending = true;
        }
        self.coin_prev = self.coin;

        if self.start1 && !self.start1_prev {
            self.start1_pending = true;
        }
        self.start1_prev = self.start1;

        if self.start2 && !self.start2_prev {
            self.start2_pending = true;
        }
        self.start2_prev = self.start2;

        // Always process pending coin insertions regardless of current 51XX mode
        if self.coin_pending {
            self.coin_pending = false;
            if self.credits < 99 {
                self.credits += 1;
            }
        }

        // Active-low Player 1 controls:
        // Bit 0=Up, Bit 1=Right, Bit 2=Down, Bit 3=Left, Bit 4=Fire, Bit 5=Start 1P, Bit 6=Start 2P
        let mut p1 = 0xFFu8;
        let mut p2 = 0xFFu8;
        if self.right {
            p1 &= !(1 << 1);
        }
        if self.left {
            p1 &= !(1 << 3);
        }
        if self.fire {
            p1 &= !(1 << 4);
        }
        if self.start1 {
            p1 &= !(1 << 5);
        }
        if self.start2 {
            p1 &= !(1 << 6);
        }

        let out = match self.mode {
            0x01 => match self.read_idx {
                0 => ((self.credits / 10) << 4) | (self.credits % 10),
                1 => p1,
                2 => p2,
                _ => 0xFF,
            },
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
                1 => p1,
                2 => p2,
                _ => 0xFF,
            },
            _ => 0xFF,
        };

        self.read_idx = (self.read_idx + 1) % 3;
        out
    }

    pub fn read_status(&self) -> u8 {
        0x10
    }
}
