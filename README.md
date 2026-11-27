# Galaga

This project will attempt to emulate the 1981 arcade game, "Galaga".

## Running

Place the following ROMs into the folder `/roms`:

| Filename    | Size  | Description                                                                      |
| ----------- | ----- | -------------------------------------------------------------------------------- |
| `gg1_1b.3p` | 4 KB  | Main CPU (Z80 #1) Program ROM (`0x0000–0x0FFF`)                                  |
| `gg1_2b.3m` | 4 KB  | Main CPU (Z80 #1) Program ROM (`0x1000–0x1FFF`)                                  |
| `gg1_3.2m`  | 4 KB  | Main CPU (Z80 #1) Program ROM (`0x2000–0x2FFF`)                                  |
| `gg1_4b.2l` | 4 KB  | Main CPU (Z80 #1) Program ROM (`0x3000–0x3FFF`)                                  |
| `gg1_5b.3f` | 4 KB  | Sub CPU (Z80 #2) Program ROM (`0x0000–0x0FFF`) — Enemy movement & formation math |
| `gg1_7b.2c` | 4 KB  | Sound CPU (Z80 #3) Program ROM (`0x0000–0x0FFF`) — 3-channel WSG audio           |
| `gg1_9.4l`  | 4 KB  | Background/Text Tile Graphics ROM (256 8x8 2bpp characters)                      |
| `gg1_11.4d` | 4 KB  | Sprite Graphics ROM (Lower half of 128 16x16 2bpp sprites)                       |
| `gg1_10.4f` | 4 KB  | Sprite Graphics ROM (Upper half of 128 16x16 2bpp sprites)                       |
| `prom-5.5n` | 32 B  | Master Color Palette PROM (32 8-bit `BBGGGRRR` RGB colors)                       |
| `prom-4.2n` | 256 B | Tile Color Lookup Table (CLUT) PROM (64 4-color palettes)                        |
| `prom-3.1c` | 256 B | Sprite Color Lookup Table (CLUT) PROM (64 4-color palettes)                      |
| `prom-1.1d` | 256 B | Sound Wavetable PROM (Eight 32-sample, 4-bit waveforms for Namco WSG)            |
| `prom-2.5c` | 256 B | Address Decoder / Timing PROM                                                    |
| `51xx.bin`  | 1 KB  | Namco 51XX (MB8843 MCU) ROM — Controls, coins, & credit handling                 |
| `54xx.bin`  | 1 KB  | Namco 54XX (MB8844 MCU) ROM — Discrete noise/explosion sound effects             |
