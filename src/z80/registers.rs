pub trait Register {
    type Value: Copy;
    fn read(&self) -> Self::Value;
    fn write(&mut self, val: Self::Value);
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct PairReg(u16);

impl PairReg {
    #[inline]
    pub fn high(&self) -> u8 {
        (self.0 >> 8) as u8
    }

    #[inline]
    pub fn set_high(&mut self, val: u8) {
        self.0 = (self.0 & 0x00FF) | ((val as u16) << 8);
    }

    #[inline]
    pub fn low(&self) -> u8 {
        self.0 as u8
    }

    #[inline]
    pub fn set_low(&mut self, val: u8) {
        self.0 = (self.0 & 0xFF00) | (val as u16);
    }

    #[inline]
    pub fn high_reg(&mut self) -> HighByte<'_> {
        HighByte(self)
    }

    #[inline]
    pub fn low_reg(&mut self) -> LowByte<'_> {
        LowByte(self)
    }
}

impl Register for PairReg {
    type Value = u16;
    #[inline]
    fn read(&self) -> u16 {
        self.0
    }
    #[inline]
    fn write(&mut self, val: u16) {
        self.0 = val;
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct WordReg(pub u16);

impl Register for WordReg {
    type Value = u16;
    #[inline]
    fn read(&self) -> u16 {
        self.0
    }
    #[inline]
    fn write(&mut self, val: u16) {
        self.0 = val;
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct ByteReg(pub u8);

impl Register for ByteReg {
    type Value = u8;
    #[inline]
    fn read(&self) -> u8 {
        self.0
    }
    #[inline]
    fn write(&mut self, val: u8) {
        self.0 = val;
    }
}

pub struct HighByte<'a>(&'a mut PairReg);

impl Register for HighByte<'_> {
    type Value = u8;
    #[inline]
    fn read(&self) -> u8 {
        self.0.high()
    }
    #[inline]
    fn write(&mut self, val: u8) {
        self.0.set_high(val);
    }
}

pub struct LowByte<'a>(&'a mut PairReg);

impl Register for LowByte<'_> {
    type Value = u8;
    #[inline]
    fn read(&self) -> u8 {
        self.0.low()
    }
    #[inline]
    fn write(&mut self, val: u8) {
        self.0.set_low(val);
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct RegisterBank {
    pub af: PairReg,
    pub bc: PairReg,
    pub de: PairReg,
    pub hl: PairReg,
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Registers {
    pub main: RegisterBank,
    pub alt: RegisterBank,
    pub i: ByteReg,  // Interrupt Register
    pub r: ByteReg,  // Refresh Register
    pub ix: WordReg, // Index Register x
    pub iy: WordReg, // Index Register y
    pub sp: WordReg, // Stack pointer
    pub pc: WordReg, // Program counter
}

impl Registers {
    pub fn new() -> Self {
        Self::default()
    }

    #[inline]
    pub fn ex_af(&mut self) {
        std::mem::swap(&mut self.main.af, &mut self.alt.af);
    }

    #[inline]
    pub fn exx(&mut self) {
        std::mem::swap(&mut self.main.bc, &mut self.alt.bc);
        std::mem::swap(&mut self.main.de, &mut self.alt.de);
        std::mem::swap(&mut self.main.hl, &mut self.alt.hl);
    }
}

#[repr(u8)]
#[derive(Clone, Copy)]
pub enum Flag {
    Sign = 0x80,
    Zero = 0x40,
    HalfCarry = 0x10,
    ParityOverflow = 0x04, // S/V bit on Z80
    AddSub = 0x02,
    Carry = 0x01,
}

impl Registers {
    #[inline]
    pub fn flag(&self, f: Flag) -> bool {
        (self.main.af.low() & (f as u8)) != 0
    }

    #[inline]
    pub fn set_flag(&mut self, f: Flag, set: bool) {
        let mut flags = self.main.af.low();
        if set {
            flags |= f as u8;
        } else {
            flags &= !(f as u8);
        }
        self.main.af.set_low(flags);
    }
}
