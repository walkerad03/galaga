struct VertexOutput {
    @builtin(position) position: vec4<f32>,
    @location(0) uv: vec2<f32>,
};

struct Uniforms {
    time: f32,
    _pad: f32,
    resolution: vec2<f32>,
};

@vertex
fn vs_main(@builtin(vertex_index) in_vertex_index: u32) -> VertexOutput {
    var out: VertexOutput;
    let x = f32(i32(in_vertex_index == 1u) * 4 - 1);
    let y = f32(i32(in_vertex_index == 2u) * 4 - 1);
    out.position = vec4<f32>(x, y, 0.0, 1.0);
    out.uv = vec2<f32>((x + 1.0) * 0.5, (1.0 - y) * 0.5);
    return out;
}

@group(0) @binding(0)
var<storage, read> vram: array<u32>;

@group(1) @binding(0)
var<uniform> uniforms: Uniforms;

const IS_COLOR_CRT: bool = true;

const SCREEN_WIDTH: u32 = 224u;
const SCREEN_HEIGHT: u32 = 288u;
const F_V: f32 = 60.61;                 // Vertical refresh rate (Hz)
const F_CLOCK: f32 = 6.144;             // Pixel clock (MHz)
const B_MINUS_3_DB: f32 = 5.5;          // Video amplifier -3 dB bandwidth (MHz)

// Electron Gun & Beam Optics
const CRT_GAMMA: f32 = 2.35;            // Child-Langmuir cathode-grid power law
const SIGMA_0: f32 = 0.285;             // Normalized Gaussian spot std dev
const BLOOM_FACTOR: f32 = 0.16;         // Space-charge beam spot widening at peak drive
const BEAM_GAIN: f32 = 1.15;            // Peak luminance drive scale


const MONO_PHOSPHOR_CIE_XY: vec2<f32> = vec2<f32>(0.270, 0.300);
const COLOR_RED_CIE_XY: vec2<f32>   = vec2<f32>(0.630, 0.340);
const COLOR_GREEN_CIE_XY: vec2<f32> = vec2<f32>(0.310, 0.595);
const COLOR_BLUE_CIE_XY: vec2<f32>  = vec2<f32>(0.155, 0.070);

// Physical Shadow Mask / Aperture Grille
// 0 = Aperture Grille | 1 = Slot Mask | 2 = Delta Dot Triad
const MASK_TYPE: u32 = 1u;
const MASK_PITCH_PX: f32 = 1.0;         // RGB triad width in source pixels
const MASK_DARK_TRANSMIT: f32 = 0.16;   // Off-subpixel mask transmission floor
const MASK_LUMINANCE_COMP: f32 = 2.10;  // Beam drive compensation for mask absorption

const AMBIENT_FLOOR: f32 = 0.00015;     // Dark arcade cabinet + tinted glass off-state
const HALATION_STRENGTH: f32 = 0.022;   // Internal faceplate reflection scatter fraction
const HALATION_RADIUS_PX: f32 = 2.2;    // Glass thickness scatter radius in texels
const HALATION_WEIGHTS: array<f32, 5> = array<f32, 5>(0.0668, 0.2417, 0.3829, 0.2417, 0.0668);

const TUBE_CURVATURE: vec2<f32> = vec2<f32>(6.5, 5.0);
const VIGNETTE_POWER: f32 = 0.18;
const BEZEL_AA_MIN_WIDTH: f32 = 0.001;
const BEZEL_AA_SCALE: f32 = 1.5;

const APPLY_MANUAL_SRGB_OETF: bool = false;

const XYZ_TO_SRGB: mat3x3<f32> = mat3x3<f32>(
    vec3<f32>( 3.2404542, -0.9692660,  0.0556434),
    vec3<f32>(-1.5371385,  1.8760108, -0.2040259),
    vec3<f32>(-0.4985314,  0.0415560,  1.0572252)
);

const PI: f32 = 3.14159265359;

fn cie_xy_to_linear_srgb(xy: vec2<f32>) -> vec3<f32> {
    let X = xy.x / xy.y;
    let Y = 1.0;
    let Z = (1.0 - xy.x - xy.y) / xy.y;

    var rgb = XYZ_TO_SRGB * vec3<f32>(X, Y, Z);
    let min_val = min(min(rgb.r, rgb.g), rgb.b);
    if (min_val < 0.0) {
        let t = -min_val / (1.0 - min_val);
        rgb = mix(rgb, vec3<f32>(1.0), t);
    }
    return rgb;
}

fn build_phosphor_matrix(r_xy: vec2<f32>, g_xy: vec2<f32>, b_xy: vec2<f32>) -> mat3x3<f32> {
    let r_col = cie_xy_to_linear_srgb(r_xy);
    let g_col = cie_xy_to_linear_srgb(g_xy);
    let b_col = cie_xy_to_linear_srgb(b_xy);

    let white_sum = r_col + g_col + b_col;
    return mat3x3<f32>(
        r_col / max(white_sum.r, 0.0001),
        g_col / max(white_sum.g, 0.0001),
        b_col / max(white_sum.b, 0.0001)
    );
}

fn evaluate_shadow_mask(uv: vec2<f32>) -> vec3<f32> {
    let pixel_coord = uv * vec2<f32>(f32(SCREEN_WIDTH), f32(SCREEN_HEIGHT)) / MASK_PITCH_PX;

    let px = fract(pixel_coord.x);
    let r_lobe = exp(-pow((px - 0.1667) / 0.13, 2.0));
    let g_lobe = exp(-pow((px - 0.5000) / 0.13, 2.0));
    let b_lobe = exp(-pow((px - 0.8333) / 0.13, 2.0));
    var mask = vec3<f32>(r_lobe, g_lobe, b_lobe);

    if (MASK_TYPE == 1u) {
        let col_idx = floor(pixel_coord.x);
        let py = fract(pixel_coord.y + (col_idx % 2.0) * 0.5);
        let slot_y = smoothstep(0.04, 0.14, py) * (1.0 - smoothstep(0.86, 0.96, py));
        mask *= slot_y;
    } else if (MASK_TYPE == 2u) {
        let row_idx = floor(pixel_coord.y);
        let px_delta = fract(pixel_coord.x + (row_idx % 2.0) * 0.5);
        let py = fract(pixel_coord.y);
        let dot_y = exp(-pow((py - 0.5) / 0.32, 2.0));
        mask = vec3<f32>(
            exp(-pow((px_delta - 0.1667) / 0.13, 2.0)),
            exp(-pow((px_delta - 0.5000) / 0.13, 2.0)),
            exp(-pow((px_delta - 0.8333) / 0.13, 2.0))
        ) * dot_y;
    }

    return mix(vec3<f32>(MASK_DARK_TRANSMIT), vec3<f32>(1.0), clamp(mask, vec3<f32>(0.0), vec3<f32>(1.0)));
}

fn sample_input_signal(x: i32, y: i32) -> vec3<f32> {
    if (x < 0 || x >= i32(SCREEN_WIDTH) || y < 0 || y >= i32(SCREEN_HEIGHT)) {
        return vec3<f32>(0.0);
    }

    let packed_rgba = vram[u32(y) * SCREEN_WIDTH + u32(x)];
    let srgb = unpack4x8unorm(packed_rgba).rgb;

    if (IS_COLOR_CRT) {
        return srgb;
    }

    let luma = dot(srgb, vec3<f32>(0.2126, 0.7152, 0.0722));
    return vec3<f32>(luma);
}

fn sample_analog_scanline(col: i32, y_float: f32) -> vec3<f32> {
    let t_px = 1.0 / F_CLOCK;
    let tau = 1.0 / (2.0 * PI * B_MINUS_3_DB);
    let decay = exp(-t_px / tau);

    let y0 = i32(floor(y_float));
    let fy = fract(y_float);

    let b_prev = sample_input_signal(col, y0 + 1);
    let b_curr = sample_input_signal(col, y0);

    let elapsed_frac = 1.0 - fy;
    return mix(b_prev, b_curr, 1.0 - pow(decay, elapsed_frac));
}

fn evaluate_scanline_energy(uv: vec2<f32>) -> vec3<f32> {
    let scan_pos = uv * vec2<f32>(f32(SCREEN_WIDTH), f32(SCREEN_HEIGHT));
    let center_col = i32(floor(scan_pos.x));
    let y_continuous = scan_pos.y - 0.5;

    var total_energy = vec3<f32>(0.0);

    for (var dx: i32 = -1; dx <= 1; dx++) {
        let col = center_col + dx;
        let line_center_x = f32(col) + 0.5;
        let dist = scan_pos.x - line_center_x;

        let drive_voltage = sample_analog_scanline(col, y_continuous);
        let beam_current = pow(clamp(drive_voltage, vec3<f32>(0.0), vec3<f32>(1.0)), vec3<f32>(CRT_GAMMA));

        let sigma = vec3<f32>(SIGMA_0) * (vec3<f32>(1.0) + BLOOM_FACTOR * beam_current);
        let gaussian = exp(-0.5 * vec3<f32>(dist * dist) / (sigma * sigma));

        total_energy += beam_current * gaussian * (vec3<f32>(SIGMA_0) / sigma);
    }

    return total_energy * BEAM_GAIN;
}

fn sample_signal_bilinear(uv: vec2<f32>) -> vec3<f32> {
    let pos = uv * vec2<f32>(f32(SCREEN_WIDTH), f32(SCREEN_HEIGHT)) - 0.5;
    let base = vec2<i32>(floor(pos));
    let f = fract(pos);

    let b00 = sample_input_signal(base.x,     base.y);
    let b10 = sample_input_signal(base.x + 1, base.y);
    let b01 = sample_input_signal(base.x,     base.y + 1);
    let b11 = sample_input_signal(base.x + 1, base.y + 1);

    return mix(mix(b00, b10, f.x), mix(b01, b11, f.x), f.y);
}

fn evaluate_faceplate_halation(uv: vec2<f32>) -> vec3<f32> {
    let texel_step = (HALATION_RADIUS_PX * 0.5) / vec2<f32>(f32(SCREEN_WIDTH), f32(SCREEN_HEIGHT));
    var accum = vec3<f32>(0.0);

    for (var dy: i32 = -2; dy <= 2; dy++) {
        let wy = HALATION_WEIGHTS[dy + 2];
        for (var dx: i32 = -2; dx <= 2; dx++) {
            let wx = HALATION_WEIGHTS[dx + 2];
            let sample_uv = uv + vec2<f32>(f32(dx), f32(dy)) * texel_step;
            let linear_sample = pow(sample_signal_bilinear(sample_uv), vec3<f32>(CRT_GAMMA));
            accum += linear_sample * (wx * wy);
        }
    }
    return accum;
}

fn crt_curve_uv(uv: vec2<f32>) -> vec2<f32> {
    var st = uv * 2.0 - 1.0;
    let offset = abs(vec2<f32>(st.y, st.x)) / TUBE_CURVATURE;
    st = st + st * offset * offset;
    return st * 0.5 + 0.5;
}

fn get_bezel_coverage(uv: vec2<f32>) -> f32 {
    let edge_dist = min(uv, 1.0 - uv);
    let d = min(edge_dist.x, edge_dist.y);
    let delta = fwidth(d);
    return smoothstep(0.0, max(delta * BEZEL_AA_SCALE, BEZEL_AA_MIN_WIDTH), d);
}

fn apply_vignette(color: vec3<f32>, uv: vec2<f32>) -> vec3<f32> {
    let vignette = uv.x * uv.y * (1.0 - uv.x) * (1.0 - uv.y);
    let factor = clamp(pow(16.0 * vignette, VIGNETTE_POWER), 0.0, 1.0);
    return color * factor;
}

fn linear_to_srgb(c: vec3<f32>) -> vec3<f32> {
    let lo = 12.92 * c;
    let hi = 1.055 * pow(max(c, vec3<f32>(0.0)), vec3<f32>(1.0 / 2.4)) - 0.055;
    return mix(lo, hi, step(vec3<f32>(0.0031308), c));
}

@fragment
fn fs_main(in: VertexOutput) -> @location(0) vec4<f32> {
    let curved_uv = crt_curve_uv(in.uv);

    let bezel_mask = get_bezel_coverage(curved_uv);
    if (bezel_mask <= 0.0) {
        return vec4<f32>(0.0, 0.0, 0.0, 1.0);
    }

    let direct_energy = evaluate_scanline_energy(curved_uv);
    let halation_energy = evaluate_faceplate_halation(curved_uv) * HALATION_STRENGTH;
    let total_energy = direct_energy + halation_energy + vec3<f32>(AMBIENT_FLOOR);

    var linear_light: vec3<f32>;

    if (IS_COLOR_CRT) {
        let phosphor_matrix = build_phosphor_matrix(COLOR_RED_CIE_XY, COLOR_GREEN_CIE_XY, COLOR_BLUE_CIE_XY);
        let phosphor_emission = phosphor_matrix * total_energy;
        let mask = evaluate_shadow_mask(curved_uv);
        linear_light = phosphor_emission * mask * MASK_LUMINANCE_COMP;
    } else {
        let mono_chroma = cie_xy_to_linear_srgb(MONO_PHOSPHOR_CIE_XY);
        linear_light = mono_chroma * total_energy.r;
    }

    linear_light = apply_vignette(linear_light, curved_uv);
    linear_light *= bezel_mask;

    let clamped = clamp(linear_light, vec3<f32>(0.0), vec3<f32>(1.0));
    let out_rgb = select(clamped, linear_to_srgb(clamped), APPLY_MANUAL_SRGB_OETF);
    return vec4<f32>(out_rgb, 1.0);
}
