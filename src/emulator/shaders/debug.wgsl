struct VertexOutput {
    @builtin(position) position: vec4<f32>,
    @location(0) uv: vec2<f32>,
};

struct TextConfig {
    cols: u32,
    rows: u32,
    _pad0: u32,
    _pad1: u32,
    fg_color: vec4<f32>,
    bg_color: vec4<f32>,
    highlight_color: vec4<f32>,
};

@group(0) @binding(0) var<uniform> config: TextConfig;
@group(0) @binding(1) var<storage, read> char_buffer: array<u32>;

@vertex
fn vs_main(@builtin(vertex_index) in_vertex_index: u32) -> VertexOutput {
    var out: VertexOutput;
    let x = f32(i32(in_vertex_index == 1u) * 4 - 1);
    let y = f32(i32(in_vertex_index == 2u) * 4 - 1);
    out.position = vec4<f32>(x, y, 0.0, 1.0);
    out.uv = vec2<f32>((x + 1.0) * 0.5, (1.0 - y) * 0.5);
    return out;
}

const FONT_8X16: array<vec4<u32>, 95> = array<vec4<u32>, 95>(
    vec4<u32>(0x00000000u, 0x00000000u, 0x00000000u, 0x00000000u), // 0x20 ' '
    vec4<u32>(0x3C180000u, 0x18183C3Cu, 0x18180018u, 0x00000000u), // 0x21 '!'
    vec4<u32>(0x66666600u, 0x00000024u, 0x00000000u, 0x00000000u), // 0x22 '"'
    vec4<u32>(0x36000000u, 0x36367F36u, 0x36367F36u, 0x00000000u), // 0x23 '#'
    vec4<u32>(0x633E1818u, 0x603E0343u, 0x3E636160u, 0x00001818u), // 0x24 '$'
    vec4<u32>(0x00000000u, 0x18306343u, 0x6163060Cu, 0x00000000u), // 0x25 '%'
    vec4<u32>(0x361C0000u, 0x3B6E1C36u, 0x6E333333u, 0x00000000u), // 0x26 '&'
    vec4<u32>(0x0C0C0C00u, 0x00000006u, 0x00000000u, 0x00000000u), // 0x27 '''
    vec4<u32>(0x18300000u, 0x0C0C0C0Cu, 0x30180C0Cu, 0x00000000u), // 0x28 '('
    vec4<u32>(0x180C0000u, 0x30303030u, 0x0C183030u, 0x00000000u), // 0x29 ')'
    vec4<u32>(0x00000000u, 0xFF3C6600u, 0x0000663Cu, 0x00000000u), // 0x2A '*'
    vec4<u32>(0x00000000u, 0x7E181800u, 0x00001818u, 0x00000000u), // 0x2B '+'
    vec4<u32>(0x00000000u, 0x00000000u, 0x18181800u, 0x0000000Cu), // 0x2C ','
    vec4<u32>(0x00000000u, 0x7F000000u, 0x00000000u, 0x00000000u), // 0x2D '-'
    vec4<u32>(0x00000000u, 0x00000000u, 0x18180000u, 0x00000000u), // 0x2E '.'
    vec4<u32>(0x00000000u, 0x18306040u, 0x0103060Cu, 0x00000000u), // 0x2F '/'
    vec4<u32>(0x361C0000u, 0x6B6B6363u, 0x1C366363u, 0x00000000u), // 0x30 '0'
    vec4<u32>(0x1C180000u, 0x1818181Eu, 0x7E181818u, 0x00000000u), // 0x31 '1'
    vec4<u32>(0x633E0000u, 0x0C183060u, 0x7F630306u, 0x00000000u), // 0x32 '2'
    vec4<u32>(0x633E0000u, 0x603C6060u, 0x3E636060u, 0x00000000u), // 0x33 '3'
    vec4<u32>(0x38300000u, 0x7F33363Cu, 0x78303030u, 0x00000000u), // 0x34 '4'
    vec4<u32>(0x037F0000u, 0x603F0303u, 0x3E636060u, 0x00000000u), // 0x35 '5'
    vec4<u32>(0x061C0000u, 0x633F0303u, 0x3E636363u, 0x00000000u), // 0x36 '6'
    vec4<u32>(0x637F0000u, 0x18306060u, 0x0C0C0C0Cu, 0x00000000u), // 0x37 '7'
    vec4<u32>(0x633E0000u, 0x633E6363u, 0x3E636363u, 0x00000000u), // 0x38 '8'
    vec4<u32>(0x633E0000u, 0x607E6363u, 0x1E306060u, 0x00000000u), // 0x39 '9'
    vec4<u32>(0x00000000u, 0x00001818u, 0x00181800u, 0x00000000u), // 0x3A ':'
    vec4<u32>(0x00000000u, 0x00001818u, 0x0C181800u, 0x00000000u), // 0x3B ';'
    vec4<u32>(0x60000000u, 0x060C1830u, 0x6030180Cu, 0x00000000u), // 0x3C '<'
    vec4<u32>(0x00000000u, 0x00007E00u, 0x0000007Eu, 0x00000000u), // 0x3D '='
    vec4<u32>(0x06000000u, 0x6030180Cu, 0x060C1830u, 0x00000000u), // 0x3E '>'
    vec4<u32>(0x633E0000u, 0x18183063u, 0x18180018u, 0x00000000u), // 0x3F '?'
    vec4<u32>(0x3E000000u, 0x7B7B6363u, 0x3E033B7Bu, 0x00000000u), // 0x40 '@'
    vec4<u32>(0x1C080000u, 0x7F636336u, 0x63636363u, 0x00000000u), // 0x41 'A'
    vec4<u32>(0x663F0000u, 0x663E6666u, 0x3F666666u, 0x00000000u), // 0x42 'B'
    vec4<u32>(0x663C0000u, 0x03030343u, 0x3C664303u, 0x00000000u), // 0x43 'C'
    vec4<u32>(0x361F0000u, 0x66666666u, 0x1F366666u, 0x00000000u), // 0x44 'D'
    vec4<u32>(0x667F0000u, 0x161E1646u, 0x7F664606u, 0x00000000u), // 0x45 'E'
    vec4<u32>(0x667F0000u, 0x161E1646u, 0x0F060606u, 0x00000000u), // 0x46 'F'
    vec4<u32>(0x663C0000u, 0x7B030343u, 0x5C666363u, 0x00000000u), // 0x47 'G'
    vec4<u32>(0x63630000u, 0x637F6363u, 0x63636363u, 0x00000000u), // 0x48 'H'
    vec4<u32>(0x183C0000u, 0x18181818u, 0x3C181818u, 0x00000000u), // 0x49 'I'
    vec4<u32>(0x30780000u, 0x30303030u, 0x1E333333u, 0x00000000u), // 0x4A 'J'
    vec4<u32>(0x66670000u, 0x1E1E3666u, 0x67666636u, 0x00000000u), // 0x4B 'K'
    vec4<u32>(0x060F0000u, 0x06060606u, 0x7F664606u, 0x00000000u), // 0x4C 'L'
    vec4<u32>(0x77630000u, 0x636B7F7Fu, 0x63636363u, 0x00000000u), // 0x4D 'M'
    vec4<u32>(0x67630000u, 0x737B7F6Fu, 0x63636363u, 0x00000000u), // 0x4E 'N'
    vec4<u32>(0x633E0000u, 0x63636363u, 0x3E636363u, 0x00000000u), // 0x4F 'O'
    vec4<u32>(0x663F0000u, 0x063E6666u, 0x0F060606u, 0x00000000u), // 0x50 'P'
    vec4<u32>(0x633E0000u, 0x63636363u, 0x3E7B6B63u, 0x00007030u), // 0x51 'Q'
    vec4<u32>(0x663F0000u, 0x363E6666u, 0x67666666u, 0x00000000u), // 0x52 'R'
    vec4<u32>(0x633E0000u, 0x301C0663u, 0x3E636360u, 0x00000000u), // 0x53 'S'
    vec4<u32>(0x7E7E0000u, 0x1818185Au, 0x3C181818u, 0x00000000u), // 0x54 'T'
    vec4<u32>(0x63630000u, 0x63636363u, 0x3E636363u, 0x00000000u), // 0x55 'U'
    vec4<u32>(0x63630000u, 0x63636363u, 0x081C3663u, 0x00000000u), // 0x56 'V'
    vec4<u32>(0x63630000u, 0x6B6B6363u, 0x36777F6Bu, 0x00000000u), // 0x57 'W'
    vec4<u32>(0x63630000u, 0x1C1C3E36u, 0x6363363Eu, 0x00000000u), // 0x58 'X'
    vec4<u32>(0x66660000u, 0x183C6666u, 0x3C181818u, 0x00000000u), // 0x59 'Y'
    vec4<u32>(0x637F0000u, 0x0C183061u, 0x7F634306u, 0x00000000u), // 0x5A 'Z'
    vec4<u32>(0x0C3C0000u, 0x0C0C0C0Cu, 0x3C0C0C0Cu, 0x00000000u), // 0x5B '['
    vec4<u32>(0x01000000u, 0x1C0E0703u, 0x40607038u, 0x00000000u), // 0x5C '\'
    vec4<u32>(0x303C0000u, 0x30303030u, 0x3C303030u, 0x00000000u), // 0x5D ']'
    vec4<u32>(0x63361C08u, 0x00000000u, 0x00000000u, 0x00000000u), // 0x5E '^'
    vec4<u32>(0x00000000u, 0x00000000u, 0x00000000u, 0x0000FF00u), // 0x5F '_'
    vec4<u32>(0x00180C0Cu, 0x00000000u, 0x00000000u, 0x00000000u), // 0x60 '`'
    vec4<u32>(0x00000000u, 0x3E301E00u, 0x6E333333u, 0x00000000u), // 0x61 'a'
    vec4<u32>(0x06070000u, 0x66361E06u, 0x3E666666u, 0x00000000u), // 0x62 'b'
    vec4<u32>(0x00000000u, 0x03633E00u, 0x3E630303u, 0x00000000u), // 0x63 'c'
    vec4<u32>(0x30380000u, 0x33363C30u, 0x6E333333u, 0x00000000u), // 0x64 'd'
    vec4<u32>(0x00000000u, 0x7F633E00u, 0x3E630303u, 0x00000000u), // 0x65 'e'
    vec4<u32>(0x361C0000u, 0x060F0626u, 0x0F060606u, 0x00000000u), // 0x66 'f'
    vec4<u32>(0x00000000u, 0x33336E00u, 0x3E333333u, 0x001E3330u), // 0x67 'g'
    vec4<u32>(0x06070000u, 0x666E3606u, 0x67666666u, 0x00000000u), // 0x68 'h'
    vec4<u32>(0x18180000u, 0x18181C00u, 0x3C181818u, 0x00000000u), // 0x69 'i'
    vec4<u32>(0x60600000u, 0x60607000u, 0x60606060u, 0x003C6666u), // 0x6A 'j'
    vec4<u32>(0x06070000u, 0x1E366606u, 0x6766361Eu, 0x00000000u), // 0x6B 'k'
    vec4<u32>(0x181C0000u, 0x18181818u, 0x3C181818u, 0x00000000u), // 0x6C 'l'
    vec4<u32>(0x00000000u, 0x6B7F3700u, 0x636B6B6Bu, 0x00000000u), // 0x6D 'm'
    vec4<u32>(0x00000000u, 0x66663B00u, 0x66666666u, 0x00000000u), // 0x6E 'n'
    vec4<u32>(0x00000000u, 0x63633E00u, 0x3E636363u, 0x00000000u), // 0x6F 'o'
    vec4<u32>(0x00000000u, 0x66663B00u, 0x3E666666u, 0x000F0606u), // 0x70 'p'
    vec4<u32>(0x00000000u, 0x33336E00u, 0x3E333333u, 0x00783030u), // 0x71 'q'
    vec4<u32>(0x00000000u, 0x666E3B00u, 0x0F060606u, 0x00000000u), // 0x72 'r'
    vec4<u32>(0x00000000u, 0x06633E00u, 0x3E63301Cu, 0x00000000u), // 0x73 's'
    vec4<u32>(0x0C080000u, 0x0C0C3F0Cu, 0x386C0C0Cu, 0x00000000u), // 0x74 't'
    vec4<u32>(0x00000000u, 0x33333300u, 0x6E333333u, 0x00000000u), // 0x75 'u'
    vec4<u32>(0x00000000u, 0x66666600u, 0x183C6666u, 0x00000000u), // 0x76 'v'
    vec4<u32>(0x00000000u, 0x6B636300u, 0x367F6B6Bu, 0x00000000u), // 0x77 'w'
    vec4<u32>(0x00000000u, 0x1C366300u, 0x63361C1Cu, 0x00000000u), // 0x78 'x'
    vec4<u32>(0x00000000u, 0x63636300u, 0x7E636363u, 0x001F3060u), // 0x79 'y'
    vec4<u32>(0x00000000u, 0x18337F00u, 0x7F63060Cu, 0x00000000u), // 0x7A 'z'
    vec4<u32>(0x18700000u, 0x180E1818u, 0x70181818u, 0x00000000u), // 0x7B '{'
    vec4<u32>(0x18180000u, 0x18001818u, 0x18181818u, 0x00000000u), // 0x7C '|'
    vec4<u32>(0x180E0000u, 0x18701818u, 0x0E181818u, 0x00000000u), // 0x7D '}'
    vec4<u32>(0x3B6E0000u, 0x00000000u, 0x00000000u, 0x00000000u), // 0x7E '~'
);

fn read_char(col: u32, row: u32) -> u32 {
    let idx = row * config.cols + col;
    let word = char_buffer[idx >> 2u];
    let shift = (idx & 3u) * 8u;
    return (word >> shift) & 0xFFu;
}

fn sample_glyph(ascii: u32, px: u32, py: u32) -> bool {
    if px >= 8u || py >= 16u {
        return false;
    }
    if ascii < 0x20u || ascii > 0x7Eu {
        return false;
    }

    let glyph = FONT_8X16[ascii - 0x20u];
    var word: u32;
    switch py >> 2u {
        case 0u: { word = glyph.x; }
        case 1u: { word = glyph.y; }
        case 2u: { word = glyph.z; }
        default: { word = glyph.w; }
    }

    let row_byte = (word >> ((py & 3u) * 8u)) & 0xFFu;
    return ((row_byte >> px) & 1u) == 1u;
}

@fragment
fn fs_main(in: VertexOutput) -> @location(0) vec4<f32> {
    // 8x18 character cell: 8x16 glyph + 2px vertical line spacing
    let total_px = vec2<f32>(f32(config.cols * 8u), f32(config.rows * 18u));
    let pixel = in.uv * total_px;

    let col = u32(pixel.x) / 8u;
    let row = u32(pixel.y) / 18u;

    if col >= config.cols || row >= config.rows {
        return config.bg_color;
    }

    let local_x = u32(pixel.x) % 8u;
    let local_y = u32(pixel.y) % 18u;

    let ch = read_char(col, row);
    let lit = sample_glyph(ch, local_x, local_y);

    let is_pc_line =
        read_char(0u, row) == 0x2Du &&
        read_char(1u, row) == 0x2Du &&
        read_char(2u, row) == 0x2Du &&
        read_char(3u, row) == 0x3Eu;

    if lit {
        if is_pc_line {
            return config.highlight_color;
        }
        return config.fg_color;
    }

    return config.bg_color;
}
