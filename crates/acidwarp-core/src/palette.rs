use crate::compat_rng::MsvcRand;

pub const RGBW_PAL: i32 = 0;
pub const W_PAL: i32 = 1;
pub const W_HALF_PAL: i32 = 2;
pub const PASTEL_PAL: i32 = 3;
pub const RGBW_LIGHTNING_PAL: i32 = 4;
pub const W_LIGHTNING_PAL: i32 = 5;
pub const W_HALF_LIGHTNING_PAL: i32 = 6;
pub const PASTEL_LIGHTNING_PAL: i32 = 7;
pub const NUM_PALETTE_TYPES: i32 = 8;

pub fn init_palette(pal: &mut [u8; 256 * 3], pal_type: i32) {
    match pal_type {
        RGBW_PAL => init_rgbw(pal),
        W_PAL => init_w(pal),
        W_HALF_PAL => init_w_half(pal),
        PASTEL_PAL => init_pastel(pal),
        RGBW_LIGHTNING_PAL => {
            init_rgbw(pal);
            add_sparkles(pal, 9);
        }
        W_LIGHTNING_PAL => {
            init_w(pal);
            add_sparkles(pal, 9);
        }
        W_HALF_LIGHTNING_PAL => {
            init_w_half(pal);
            add_sparkles(pal, 9);
        }
        PASTEL_LIGHTNING_PAL => {
            init_pastel(pal);
            add_sparkles(pal, 9);
        }
        _ => init_w(pal),
    }
}

pub fn add_sparkles(pal: &mut [u8; 256 * 3], sparkle_amount: u8) {
    for reg in (1..256).step_by(4) {
        let i = reg * 3;
        pal[i] = pal[i].saturating_add(sparkle_amount).min(63);
        pal[i + 1] = pal[i + 1].saturating_add(sparkle_amount).min(63);
        pal[i + 2] = pal[i + 2].saturating_add(sparkle_amount).min(63);
    }
}

fn init_rgbw(pal: &mut [u8; 256 * 3]) {
    for reg in 0..32usize {
        pal[reg * 3] = (reg as u8) * 2;
        pal[(reg + 64) * 3] = 0;
        pal[(reg + 128) * 3] = 0;
        pal[(reg + 192) * 3] = (reg as u8) * 2;

        pal[reg * 3 + 1] = 0;
        pal[(reg + 64) * 3 + 1] = (reg as u8) * 2;
        pal[(reg + 128) * 3 + 1] = 0;
        pal[(reg + 192) * 3 + 1] = (reg as u8) * 2;

        pal[reg * 3 + 2] = 0;
        pal[(reg + 64) * 3 + 2] = 0;
        pal[(reg + 128) * 3 + 2] = (reg as u8) * 2;
        pal[(reg + 192) * 3 + 2] = (reg as u8) * 2;
    }

    for reg in 32..64usize {
        let v = ((63 - reg) as u8) * 2;
        pal[reg * 3] = v;
        pal[(reg + 64) * 3] = 0;
        pal[(reg + 128) * 3] = 0;
        pal[(reg + 192) * 3] = v;

        pal[reg * 3 + 1] = 0;
        pal[(reg + 64) * 3 + 1] = v;
        pal[(reg + 128) * 3 + 1] = 0;
        pal[(reg + 192) * 3 + 1] = v;

        pal[reg * 3 + 2] = 0;
        pal[(reg + 64) * 3 + 2] = 0;
        pal[(reg + 128) * 3 + 2] = v;
        pal[(reg + 192) * 3 + 2] = v;
    }
}

fn init_w(pal: &mut [u8; 256 * 3]) {
    for reg in 0..128usize {
        let v = (reg / 2) as u8;
        pal[reg * 3] = v;
        pal[reg * 3 + 1] = v;
        pal[reg * 3 + 2] = v;
    }
    for reg in 128..256usize {
        let v = ((255 - reg) / 2) as u8;
        pal[reg * 3] = v;
        pal[reg * 3 + 1] = v;
        pal[reg * 3 + 2] = v;
    }
}

fn init_w_half(pal: &mut [u8; 256 * 3]) {
    for reg in 0..64usize {
        let v = reg as u8;
        let i = reg * 3;
        pal[i] = v;
        pal[i + 1] = v;
        pal[i + 2] = v;

        let v2 = (63 - reg) as u8;
        let j = (reg + 64) * 3;
        pal[j] = v2;
        pal[j + 1] = v2;
        pal[j + 2] = v2;
    }
    for reg in 128..256usize {
        let i = reg * 3;
        pal[i] = 0;
        pal[i + 1] = 0;
        pal[i + 2] = 0;
    }
}

fn init_pastel(pal: &mut [u8; 256 * 3]) {
    for reg in 0..128usize {
        let v = (31 + reg / 4) as u8;
        let i = reg * 3;
        pal[i] = v;
        pal[i + 1] = v;
        pal[i + 2] = v;

        let vr = (31 + (127 - reg) / 4) as u8;
        let j = (reg + 128) * 3;
        pal[j] = vr;
        pal[j + 1] = vr;
        pal[j + 2] = vr;
    }
}

pub fn fade_to_white(pal: &mut [u8; 256 * 3]) -> bool {
    let mut n = 0;
    for v in pal.iter_mut().skip(3) {
        if *v < 63 {
            *v += 1;
        } else {
            n += 1;
        }
    }
    n >= 765
}

pub fn fade_to_black(pal: &mut [u8; 256 * 3]) -> bool {
    let mut n = 0;
    for v in pal.iter_mut().skip(3) {
        if *v > 0 {
            *v -= 1;
        } else {
            n += 1;
        }
    }
    n >= 765
}

pub fn fade_to_target(pal: &mut [u8; 256 * 3], target: &[u8; 256 * 3]) -> bool {
    let mut n = 0;
    for (a, b) in pal.iter_mut().zip(target.iter()).skip(3) {
        if *a < *b {
            *a += 1;
        } else if *a > *b {
            *a -= 1;
        } else {
            n += 1;
        }
    }
    n >= 765
}

pub fn maybe_invert_roll_direction(rng: &mut MsvcRand, red: &mut bool, green: &mut bool, blue: &mut bool) {
    match rng.random_mod(256) {
        0 => *red = !*red,
        1 => *green = !*green,
        2 => *blue = !*blue,
        _ => {}
    }
}

pub fn roll_rgb_palette(pal: &mut [u8; 256 * 3], red_back: bool, green_back: bool, blue_back: bool) {
    let temp_red = if !red_back { pal[3] } else { pal[765] };
    let temp_grn = if !green_back { pal[4] } else { pal[766] };
    let temp_blu = if !blue_back { pal[5] } else { pal[767] };

    for reg in 1..255usize {
        let mut byte = reg * 3;
        if !red_back {
            pal[byte] = pal[byte + 3];
        } else {
            pal[768 - byte] = pal[765 - byte];
        }
        byte += 1;

        if !green_back {
            pal[byte] = pal[byte + 3];
        } else {
            pal[770 - byte] = pal[767 - byte];
        }
        byte += 1;

        if !blue_back {
            pal[byte] = pal[byte + 3];
        } else {
            pal[772 - byte] = pal[769 - byte];
        }
    }

    if !red_back {
        pal[765] = temp_red;
    } else {
        pal[3] = temp_red;
    }
    if !green_back {
        pal[766] = temp_grn;
    } else {
        pal[4] = temp_grn;
    }
    if !blue_back {
        pal[767] = temp_blu;
    } else {
        pal[5] = temp_blu;
    }
}