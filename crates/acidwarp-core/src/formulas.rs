use crate::compat_rng::MsvcRand;
use crate::lut::{lut_angle, lut_cos, lut_dist, lut_sin, ANGLE_UNIT};

#[inline]
fn idx(xmax: usize, x: usize, y: usize) -> usize {
    xmax * y + x
}

pub fn generate_image(image_func_num: i32, buf: &mut [u8], xmax: usize, ymax: usize, colormax: i32, rng: &mut MsvcRand) {
    let xcenter = (xmax / 2) as i32;
    let ycenter = (ymax / 2) as i32;

    let x1 = rng.random_mod(40) - 20;
    let x2 = rng.random_mod(40) - 20;
    let x3 = rng.random_mod(40) - 20;
    let x4 = rng.random_mod(40) - 20;
    let y1 = rng.random_mod(40) - 20;
    let y2 = rng.random_mod(40) - 20;
    let y3 = rng.random_mod(40) - 20;
    let y4 = rng.random_mod(40) - 20;

    let _a1 = rng.random_mod(ANGLE_UNIT);
    let _a2 = rng.random_mod(ANGLE_UNIT);
    let _a3 = rng.random_mod(ANGLE_UNIT);
    let _a4 = rng.random_mod(ANGLE_UNIT);

    for y in 0..ymax as i32 {
        for x in 0..xmax as i32 {
            let mut dx = x - xcenter;
            let mut dy = y - ycenter;
            let mut dist = lut_dist(dx, dy);
            let mut angle = lut_angle(dx, dy);

            let mut color: i32 = match image_func_num {
                0 => {
                    angle
                        + lut_sin(dist * 10) / 64
                        + lut_cos(x * ANGLE_UNIT / xmax as i32 * 2) / 32
                        + lut_cos(y * ANGLE_UNIT / ymax as i32 * 2) / 32
                }
                1 => {
                    angle
                        + lut_sin(dist * 10) / 16
                        + lut_cos(x * ANGLE_UNIT / xmax as i32 * 2) / 8
                        + lut_cos(y * ANGLE_UNIT / ymax as i32 * 2) / 8
                }
                2 => {
                    lut_sin(lut_dist(dx + x1, dy + y1) * 4) / 32
                        + lut_sin(lut_dist(dx + x2, dy + y2) * 8) / 32
                        + lut_sin(lut_dist(dx + x3, dy + y3) * 16) / 32
                        + lut_sin(lut_dist(dx + x4, dy + y4) * 32) / 32
                }
                3 => {
                    angle
                        + lut_sin(lut_dist(dx + 20, dy) * 10) / 32
                        + angle
                        + lut_sin(lut_dist(dx - 20, dy) * 10) / 32
                }
                4 => lut_sin(dist) / 16,
                5 => {
                    lut_cos(x * ANGLE_UNIT / xmax as i32) / 8
                        + lut_cos(y * ANGLE_UNIT / ymax as i32) / 8
                        + angle
                        + lut_sin(dist) / 32
                }
                6 => {
                    lut_sin(lut_dist(dx, dy - 20) * 4) / 32
                        + lut_sin(lut_dist(dx + 20, dy + 20) * 4) / 32
                        + lut_sin(lut_dist(dx - 20, dy + 20) * 4) / 32
                }
                7 => {
                    angle
                        + lut_sin(lut_dist(dx, dy - 20) * 8) / 32
                        + lut_sin(lut_dist(dx + 20, dy + 20) * 8) / 32
                        + lut_sin(lut_dist(dx - 20, dy + 20) * 8) / 32
                }
                8 => {
                    lut_sin(lut_dist(dx, dy - 20) * 12) / 32
                        + lut_sin(lut_dist(dx + 20, dy + 20) * 12) / 32
                        + lut_sin(lut_dist(dx - 20, dy + 20) * 12) / 32
                }
                9 => dist + lut_sin(5 * angle) / 64,
                10 => {
                    lut_cos(x * ANGLE_UNIT / xmax as i32 * 2) / 4
                        + lut_cos(y * ANGLE_UNIT / ymax as i32 * 2) / 4
                }
                11 => {
                    lut_cos(x * ANGLE_UNIT / xmax as i32) / 8
                        + lut_cos(y * ANGLE_UNIT / ymax as i32) / 8
                }
                12 => dist,
                13 => angle,
                14 => angle + lut_sin(dist * 8) / 32,
                15 => lut_sin(dist * 4) / 32,
                16 => dist + lut_sin(dist * 4) / 32,
                17 => {
                    lut_sin(lut_cos(2 * x * ANGLE_UNIT / xmax as i32)) / (20 + dist)
                        + lut_sin(lut_cos(2 * y * ANGLE_UNIT / ymax as i32)) / (20 + dist)
                }
                18 => {
                    lut_cos(7 * x * ANGLE_UNIT / xmax as i32) / (20 + dist)
                        + lut_cos(7 * y * ANGLE_UNIT / ymax as i32) / (20 + dist)
                }
                19 => {
                    lut_cos(17 * x * ANGLE_UNIT / xmax as i32) / (20 + dist)
                        + lut_cos(17 * y * ANGLE_UNIT / ymax as i32) / (20 + dist)
                }
                20 => {
                    lut_cos(17 * x * ANGLE_UNIT / xmax as i32) / 32
                        + lut_cos(17 * y * ANGLE_UNIT / ymax as i32) / 32
                        + dist
                        + angle
                }
                21 => {
                    lut_cos(7 * x * ANGLE_UNIT / xmax as i32) / 32
                        + lut_cos(7 * y * ANGLE_UNIT / ymax as i32) / 32
                        + dist
                }
                22 => {
                    lut_cos(7 * x * ANGLE_UNIT / xmax as i32) / 32
                        + lut_cos(7 * y * ANGLE_UNIT / ymax as i32) / 32
                        + lut_cos(11 * x * ANGLE_UNIT / xmax as i32) / 32
                        + lut_cos(11 * y * ANGLE_UNIT / ymax as i32) / 32
                }
                23 => lut_sin(angle * 7) / 32,
                24 => {
                    lut_sin(lut_dist(dx + x1, dy + y1) * 2) / 12
                        + lut_sin(lut_dist(dx + x2, dy + y2) * 4) / 12
                        + lut_sin(lut_dist(dx + x3, dy + y3) * 6) / 12
                        + lut_sin(lut_dist(dx + x4, dy + y4) * 8) / 12
                }
                25 => {
                    angle
                        + lut_sin(lut_dist(dx + x1, dy + y1) * 2) / 16
                        + angle
                        + lut_sin(lut_dist(dx + x2, dy + y2) * 4) / 16
                        + lut_sin(lut_dist(dx + x3, dy + y3) * 6) / 8
                        + lut_sin(lut_dist(dx + x4, dy + y4) * 8) / 8
                }
                26 => {
                    angle
                        + lut_sin(lut_dist(dx + x1, dy + y1) * 2) / 12
                        + angle
                        + lut_sin(lut_dist(dx + x2, dy + y2) * 4) / 12
                        + angle
                        + lut_sin(lut_dist(dx + x3, dy + y3) * 6) / 12
                        + angle
                        + lut_sin(lut_dist(dx + x4, dy + y4) * 8) / 12
                }
                27 => {
                    lut_sin(lut_dist(dx + x1, dy + y1) * 2) / 32
                        + lut_sin(lut_dist(dx + x2, dy + y2) * 4) / 32
                        + lut_sin(lut_dist(dx + x3, dy + y3) * 6) / 32
                        + lut_sin(lut_dist(dx + x4, dy + y4) * 8) / 32
                }
                28 => {
                    if y == 0 || x == 0 {
                        rng.random_mod(16)
                    } else {
                        let left = buf[idx(xmax, (x - 1) as usize, y as usize)] as i32;
                        let up = buf[idx(xmax, x as usize, (y - 1) as usize)] as i32;
                        (left + up) / 2 + rng.random_mod(16) - 8
                    }
                }
                29 => {
                    if y == 0 || x == 0 {
                        rng.random_mod(1024)
                    } else {
                        let left = buf[idx(xmax, (x - 1) as usize, y as usize)] as i32;
                        let up = buf[idx(xmax, x as usize, (y - 1) as usize)] as i32;
                        dist / 6 + (left + up) / 2 + rng.random_mod(16) - 8
                    }
                }
                30 => {
                    lut_sin(lut_dist(dx, dy - 20) * 4) / 32
                        ^ lut_sin(lut_dist(dx + 20, dy + 20) * 4) / 32
                        ^ lut_sin(lut_dist(dx - 20, dy + 20) * 4) / 32
                }
                31 => (angle % (ANGLE_UNIT / 4)) ^ dist,
                32 => dy ^ dx,
                33 => {
                    let mut c = if y == 0 || x == 0 {
                        rng.random_mod(16)
                    } else {
                        let left = buf[idx(xmax, (x - 1) as usize, y as usize)] as i32;
                        let up = buf[idx(xmax, x as usize, (y - 1) as usize)] as i32;
                        (left + up) / 2
                    };
                    c += rng.random_mod(2) - 1;
                    if c < 64 {
                        c += rng.random_mod(16) - 8;
                    }
                    c
                }
                34 => {
                    let mut c = if y == 0 || x == 0 {
                        rng.random_mod(16)
                    } else {
                        let left = buf[idx(xmax, (x - 1) as usize, y as usize)] as i32;
                        let up = buf[idx(xmax, x as usize, (y - 1) as usize)] as i32;
                        (left + up) / 2
                    };
                    if c < 100 {
                        c += rng.random_mod(16) - 8;
                    }
                    c
                }
                35 => {
                    let c = angle + lut_sin(dist * 8) / 32;
                    dx = x - xcenter;
                    dy = (y - ycenter) * 2;
                    dist = lut_dist(dx, dy);
                    angle = lut_angle(dx, dy);
                    (c + angle + lut_sin(dist * 8) / 32) / 2
                }
                36 => {
                    let c = angle
                        + lut_sin(dist * 10) / 16
                        + lut_cos(x * ANGLE_UNIT / xmax as i32 * 2) / 8
                        + lut_cos(y * ANGLE_UNIT / ymax as i32 * 2) / 8;
                    dx = x - xcenter;
                    dy = (y - ycenter) * 2;
                    dist = lut_dist(dx, dy);
                    angle = lut_angle(dx, dy);
                    (c + angle + lut_sin(dist * 8) / 32) / 2
                }
                37 => {
                    let c = angle
                        + lut_sin(dist * 10) / 16
                        + lut_cos(x * ANGLE_UNIT / xmax as i32 * 2) / 8
                        + lut_cos(y * ANGLE_UNIT / ymax as i32 * 2) / 8;
                    dx = x - xcenter;
                    dy = (y - ycenter) * 2;
                    dist = lut_dist(dx, dy);
                    angle = lut_angle(dx, dy);
                    (c
                        + angle
                        + lut_sin(dist * 10) / 16
                        + lut_cos(x * ANGLE_UNIT / xmax as i32 * 2) / 8
                        + lut_cos(y * ANGLE_UNIT / ymax as i32 * 2) / 8)
                        / 2
                }
                38 => {
                    if dy % 2 != 0 {
                        dy *= 2;
                        dist = lut_dist(dx, dy);
                        angle = lut_angle(dx, dy);
                    }
                    angle + lut_sin(dist * 8) / 32
                }
                39 => {
                    let c = (angle % (ANGLE_UNIT / 4)) ^ dist;
                    dx = x - xcenter;
                    dy = (y - ycenter) * 2;
                    dist = lut_dist(dx, dy);
                    angle = lut_angle(dx, dy);
                    (c + ((angle % (ANGLE_UNIT / 4)) ^ dist)) / 2
                }
                40 => {
                    let c = dy ^ dx;
                    dx = x - xcenter;
                    dy = (y - ycenter) * 2;
                    (c + (dy ^ dx)) / 2
                }
                _ => rng.random_mod(colormax - 1) + 1,
            };

            color %= colormax - 1;
            if color < 0 {
                color += colormax - 1;
            }
            color += 1;
            buf[idx(xmax, x as usize, y as usize)] = color as u8;
        }
    }
}