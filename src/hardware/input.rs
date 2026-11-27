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
    credits: u8,
    coin_prev: bool,
    start1_prev: bool,
    start2_prev: bool,

    pub left: bool,
    pub right: bool,
    pub fire: bool,
    pub coin: bool,
    pub start1: bool,
    pub start2: bool,
}

impl Namco51xx {
    pub fn write_command(&mut self, cmd: u8) {
        self.last_cmd = cmd;
        self.mode = cmd & 0x0F;
        self.read_idx = 0;

        if self.mode == 0x01 {
            self.credits = 0;
        }
    }

    pub fn read_data(&mut self) -> u8 {
        if self.coin && !self.coin_prev {
            if self.credits < 99 {
                self.credits += 1;
            }
        }
        self.coin_prev = self.coin;

        let start1_edge = self.start1 && !self.start1_prev;
        let start2_edge = self.start2 && !self.start2_prev;
        self.start1_prev = self.start1;
        self.start2_prev = self.start2;

        let mut p1 = 0xFFu8;
        if self.right {
            p1 &= !(1 << 1);
        }
        if self.left {
            p1 &= !(1 << 3);
        }
        if self.fire {
            p1 &= !(1 << 4);
        }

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

        let out = match self.mode {
            0x02 => match self.read_idx {
                0 => {
                    if start1_edge && self.credits >= 1 {
                        self.credits -= 1;
                    } else if start2_edge && self.credits >= 2 {
                        self.credits -= 2;
                    }
                    if self.credits == 0 {
                        0x80
                    } else {
                        0x80 | ((self.credits / 10) << 4) | (self.credits % 10)
                    }
                }
                1 => p1,
                _ => 0xFF,
            },

            0x05 => match self.read_idx {
                0 => sys,
                1 => p1,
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
