use crate::hardware::{romset::GalagaRomSet, traits::Video};

pub const SCREEN_WIDTH: usize = 224;
pub const SCREEN_HEIGHT: usize = 288;

pub struct GalagaVideo {
    color_lut: [[u8; 4]; 32],
    tile_clut: [u8; 256],
    sprite_clut: [u8; 256],
    tiles: [[[u8; 8]; 8]; 256],
    sprites: [[[u8; 16]; 16]; 128],
}

impl GalagaVideo {
    #[inline]
    fn tilemap_offset(col: usize, row: usize) -> usize {
        if row < 2 {
            // Top 2 rows: 0x3C0..=0x3FF (right-to-left)
            0x3C0 + row * 32 + (29 - col)
        } else if row >= 34 {
            // Bottom 2 rows: 0x000..=0x03F (right-to-left)
            (row - 34) * 32 + (29 - col)
        } else {
            // Middle 32 rows: 0x040..=0x3BF (column-major, right-to-left)
            0x040 + (27 - col) * 32 + (row - 2)
        }
    }
}

impl Video for GalagaVideo {
    type Roms = GalagaRomSet;

    fn new(roms: &GalagaRomSet) -> Self {
        let mut color_lut = [[0u8; 4]; 32];
        for (i, &byte) in roms.palette_prom.iter().take(32).enumerate() {
            let r = ((byte >> 0) & 1) * 0x21 + ((byte >> 1) & 1) * 0x47 + ((byte >> 2) & 1) * 0x97;
            let g = ((byte >> 3) & 1) * 0x21 + ((byte >> 4) & 1) * 0x47 + ((byte >> 5) & 1) * 0x97;
            let b = ((byte >> 6) & 1) * 0x51 + ((byte >> 7) & 1) * 0xAE;
            color_lut[i] = [r, g, b, 0xFF];
        }

        let mut tile_clut = [0u8; 256];
        tile_clut.copy_from_slice(&roms.tile_clut[..256]);

        let mut sprite_clut = [0u8; 256];
        sprite_clut.copy_from_slice(&roms.sprite_clut[..256]);

        let mut tiles = [[[0u8; 8]; 8]; 256];
        for t in 0..256 {
            let base = t * 16;
            for half in 0..2 {
                let y_base = (1 - half) * 4;
                for col in 0..8 {
                    let b = roms.gfx_tiles[base + half * 8 + col];
                    let x = 7 - col;
                    for row in 0..4 {
                        let lo = (b >> row) & 1;
                        let hi = (b >> (row + 4)) & 1;
                        tiles[t][y_base + (3 - row)][x] = (hi << 1) | lo;
                    }
                }
            }
        }

        let mut sprites = [[[0u8; 16]; 16]; 128];
        const QUAD_OFFSETS: [(usize, usize); 4] = [
            (8, 0), // Top-Right
            (8, 8), // Bottom-Right
            (0, 0), // Top-Left
            (0, 8), // Bottom-Left
        ];
        for s in 0..128 {
            let base = s * 64;
            for (quad, &(qx, qy)) in QUAD_OFFSETS.iter().enumerate() {
                let q_base = base + quad * 16;
                for half in 0..2 {
                    let y_base = qy + half * 4;
                    for col in 0..8 {
                        let b = roms.gfx_sprites[q_base + half * 8 + col];
                        let x = qx + (7 - col);
                        for row in 0..4 {
                            let lo = (b >> row) & 1;
                            let hi = (b >> (row + 4)) & 1;
                            sprites[s][y_base + (3 - row)][x] = (hi << 1) | lo;
                        }
                    }
                }
            }
        }

        Self {
            color_lut,
            tile_clut,
            sprite_clut,
            tiles,
            sprites,
        }
    }

    fn render_frame(&self, mem: &[u8], rgba: &mut [u8]) {
        // Background tilemap (VRAM at 0x8000, Color RAM at 0x8400)
        for row in 0..36 {
            for col in 0..28 {
                let offset = Self::tilemap_offset(col, row);
                let tile_idx = mem[offset] as usize;
                let pal_idx = (mem[0x0400 + offset] & 0x3F) as usize;
                let tile = &self.tiles[tile_idx];

                for py in 0..8 {
                    let screen_y = row * 8 + py;
                    for px in 0..8 {
                        let screen_x = col * 8 + px;
                        let pixel_2bit = tile[py][px] as usize;
                        let color_idx = (self.tile_clut[pal_idx * 4 + pixel_2bit] & 0x1F) as usize;
                        let dst = (screen_y * SCREEN_WIDTH + screen_x) * 4;
                        rgba[dst..dst + 4].copy_from_slice(&self.color_lut[color_idx]);
                    }
                }
            }
        }

        for s in (0..64).rev() {
            let offset = s * 2;
            let attr0 = mem[0x0B80 + offset];
            let attr1 = mem[0x0B80 + offset + 1];
            let pos0 = mem[0x1380 + offset];
            let pos1 = mem[0x1380 + offset + 1];
            let ctrl0 = mem[0x1B80 + offset];
            let ctrl1 = mem[0x1B80 + offset + 1];

            let sprite_idx = (attr0 & 0x7F) as usize;
            let pal_idx = (attr1 & 0x3F) as usize;

            let flip_y = (ctrl0 & 0x01) != 0;
            let flip_x = (ctrl0 & 0x02) != 0;
            let double_y = (ctrl0 & 0x04) != 0;
            let double_x = (ctrl0 & 0x08) != 0;

            let raw_x = pos0 as i32;
            let raw_y = (pos1 as i32) | (((ctrl1 & 0x01) as i32) << 8);

            let width = if double_x { 32 } else { 16 };
            let height = if double_y { 32 } else { 16 };

            let screen_x0 = raw_x - 16;
            let screen_y0 = raw_y - 32;

            for py in 0..height {
                let sy = screen_y0 + py;
                if !(0..SCREEN_HEIGHT as i32).contains(&sy) {
                    continue;
                }
                let sub_y = if double_y { (py / 16) as usize } else { 0 };
                let tile_row = if flip_y && double_y { 1 - sub_y } else { sub_y };
                let local_y = (py % 16) as usize;
                let src_y = if flip_y { 15 - local_y } else { local_y };

                for px in 0..width {
                    let sx = screen_x0 + px;
                    if !(0..SCREEN_WIDTH as i32).contains(&sx) {
                        continue;
                    }
                    let sub_x = if double_x { (px / 16) as usize } else { 0 };
                    let tile_col = if flip_x && double_x { 1 - sub_x } else { sub_x };
                    let local_x = (px % 16) as usize;
                    let src_x = if flip_x { 15 - local_x } else { local_x };

                    let code_offset = tile_col * 2 + tile_row;
                    let sprite = &self.sprites[(sprite_idx + code_offset) & 0x7F];
                    let pixel_2bit = sprite[src_y][src_x] as usize;

                    let clut_val = self.sprite_clut[pal_idx * 4 + pixel_2bit] & 0x1F;
                    if clut_val == 0x0F {
                        continue;
                    }

                    let dst = (sy as usize * SCREEN_WIDTH + sx as usize) * 4;
                    rgba[dst..dst + 4].copy_from_slice(&self.color_lut[clut_val as usize]);
                }
            }
        }
    }
}
