use crate::hardware::traits::RomSet;

#[allow(dead_code)]
pub struct GalagaRomSet {
    pub program_1: Vec<u8>,
    pub program_2: Vec<u8>,
    pub program_3: Vec<u8>,
    pub gfx_tiles: Vec<u8>,
    pub gfx_sprites: Vec<u8>,
    pub palette_prom: Vec<u8>,
    pub tile_clut: Vec<u8>,
    pub sprite_clut: Vec<u8>,
    pub sound_prom: Vec<u8>,
    pub timing_prom: Vec<u8>,
}

impl RomSet for GalagaRomSet {
    fn load_embedded() -> Self {
        let program_1 = {
            let mut prog = Vec::with_capacity(0x4000);
            prog.extend_from_slice(include_bytes!("../../roms/gg1_1b.3p"));
            prog.extend_from_slice(include_bytes!("../../roms/gg1_2b.3m"));
            prog.extend_from_slice(include_bytes!("../../roms/gg1_3.2m"));
            prog.extend_from_slice(include_bytes!("../../roms/gg1_4b.2l"));
            prog
        };

        let gfx_sprites = {
            let mut sprites = Vec::with_capacity(0x2000);
            sprites.extend_from_slice(include_bytes!("../../roms/gg1_11.4d"));
            sprites.extend_from_slice(include_bytes!("../../roms/gg1_10.4f"));
            sprites
        };

        Self {
            program_1,
            program_2: include_bytes!("../../roms/gg1_5b.3f").to_vec(),
            program_3: include_bytes!("../../roms/gg1_7b.2c").to_vec(),
            gfx_tiles: include_bytes!("../../roms/gg1_9.4l").to_vec(),
            gfx_sprites,
            palette_prom: include_bytes!("../../roms/prom-5.5n").to_vec(),
            tile_clut: include_bytes!("../../roms/prom-4.2n").to_vec(),
            sprite_clut: include_bytes!("../../roms/prom-3.1c").to_vec(),
            sound_prom: include_bytes!("../../roms/prom-1.1d").to_vec(),
            timing_prom: include_bytes!("../../roms/prom-2.5c").to_vec(),
        }
    }
}
