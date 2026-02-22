mod generated {
    include!("generated_lut.rs");
}

pub const ANGLE_UNIT: i32 = 256;
pub const ANGLE_UNIT_QUART: i32 = ANGLE_UNIT / 4;
pub const ANGLE_UNIT_HALF: i32 = ANGLE_UNIT / 2;
pub const ANGLE_UNIT_THREE_QUARTERS: i32 = ANGLE_UNIT * 3 / 4;
pub const FRAME_SIZE: i32 = 1023;

#[inline]
pub fn lut_sin(mut angle: i32) -> i32 {
    if angle < 0 {
        angle = -angle + ANGLE_UNIT_HALF;
    }
    angle %= ANGLE_UNIT;
    generated::SIN_TABLE[(angle * 4) as usize]
}

#[inline]
pub fn lut_cos(angle: i32) -> i32 {
    lut_sin(angle + ANGLE_UNIT_QUART)
}

#[inline]
pub fn lut_angle(mut x: i32, mut y: i32) -> i32 {
    let quadrant: i32;
    let mut swap;

    if x.saturating_mul(y) > 0 {
        if x < 0 {
            quadrant = 3;
            x = -x;
            y = -y;
        } else {
            quadrant = 1;
        }
    } else {
        let mut q = 1;
        if x < 0 {
            q = 2;
            swap = -x;
            x = y;
            y = swap;
        }
        if y < 0 {
            q = 4;
            swap = -y;
            y = x;
            x = swap;
        }
        quadrant = q;
    }

    let angle = if x < y {
        if y != 0 {
            ANGLE_UNIT_QUART - generated::FRAME_EDGE_ANGLE[(FRAME_SIZE * x / y) as usize] - 1
        } else {
            ANGLE_UNIT_QUART
        }
    } else if x != 0 {
        generated::FRAME_EDGE_ANGLE[(FRAME_SIZE * y / x) as usize]
    } else {
        0
    };

    match quadrant {
        1 => angle,
        2 => angle + ANGLE_UNIT_QUART,
        3 => angle + ANGLE_UNIT_HALF,
        4 => angle + ANGLE_UNIT_THREE_QUARTERS,
        _ => -1,
    }
}

#[inline]
pub fn lut_dist(mut x: i32, mut y: i32) -> i32 {
    x = x.abs();
    y = y.abs();

    if y == 0 {
        return x;
    }
    if x == 0 {
        return y;
    }

    if x < y {
        generated::FRAME_EDGE_DISTANCE[(FRAME_SIZE * x / y) as usize] * y / FRAME_SIZE
    } else {
        generated::FRAME_EDGE_DISTANCE[(FRAME_SIZE * y / x) as usize] * x / FRAME_SIZE
    }
}