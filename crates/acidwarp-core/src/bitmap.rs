mod generated {
    include!("generated_title.rs");
}

use crate::compat_rng::MsvcRand;

pub const X_TITLE: usize = 80;
pub const Y_TITLE: usize = 98;

pub fn write_title_bitmap(buf: &mut [u8], xmax: usize, ymax: usize, rng: &mut MsvcRand) {
    let x_map = X_TITLE;
    let y_map = Y_TITLE;

    let beg_x = (xmax as i32 - 2 * x_map as i32) / 2;
    let beg_y = (ymax as i32 - 2 * y_map as i32) / 2;
    let end_x = 2 * x_map as i32 + beg_x;
    let end_y = 2 * y_map as i32 + beg_y;

    if beg_x < 0 || beg_y < 0 || end_x >= xmax as i32 || end_y >= ymax as i32 {
        return;
    }

    for y in (beg_y as usize..end_y as usize).step_by(2) {
        for x in (beg_x as usize..end_x as usize).step_by(2) {
            let tx = (x - beg_x as usize) / 2;
            let ty = (y - beg_y as usize) / 2;
            let index = x_map * ty + tx;
            let mut bits2 = generated::TITLE_DATA[index / 4] as i32;

            bits2 = match index % 4 {
                0 => (bits2 & 0xc0) >> 6,
                1 => (bits2 & 0x30) >> 4,
                2 => (bits2 & 0x0c) >> 2,
                _ => bits2 & 0x03,
            };

            let base = match bits2 {
                0 => 192,
                1 => 201,
                2 => 209,
                _ => 217,
            };

            let p00 = (base + rng.random_mod(8)) as u8;
            let p10 = (base + rng.random_mod(8)) as u8;
            let p01 = (base + rng.random_mod(8)) as u8;
            let p11 = (base + rng.random_mod(8)) as u8;

            buf[xmax * (y + 0) + (x + 0)] = p00;
            buf[xmax * (y + 1) + (x + 0)] = p10;
            buf[xmax * (y + 0) + (x + 1)] = p01;
            buf[xmax * (y + 1) + (x + 1)] = p11;
        }
    }
}