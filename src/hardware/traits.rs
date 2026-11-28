pub trait Bus {
    fn mem_read(&self, addr: u16) -> u8;
    fn mem_write(&mut self, addr: u16, byte: u8);
    fn io_read(&mut self, port: u16) -> u8;
    fn io_write(&mut self, port: u16, byte: u8);
    fn poll_irq(&mut self) -> Option<u8>;
}

pub trait Cpu {
    fn step<B: Bus>(&mut self, bus: &mut B) -> u32;
    fn interrupt<B: Bus>(&mut self, bus: &mut B, vector: u8) -> u32;
    fn nmi<B: Bus>(&mut self, bus: &mut B) -> u32;
}

pub trait RomSet {
    fn load_embedded() -> Self;
}

pub trait Sound {
    fn new(prom_1rm: &[u8], output_sample_rate: u32) -> Self;
    fn write_register(&mut self, offset: u16, val: u8);
    fn step(&mut self, cpu_tstates: u32);
}

pub trait Video {
    type Roms: RomSet;
    fn new(roms: &Self::Roms) -> Self;
    fn render_frame(&mut self, mem: &[u8], starfield_regs: &[u8; 8], rgba: &mut [u8]);
}
