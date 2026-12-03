//! One height field on a cube of half-size `HALF`: stone inside, air outside, sea at the base radius.

use base_api::blocks::{DIRT, SAND, STONE, WATER};
use weft_sdk::noise::fixed;
use weft_sdk::*;

use crate::HALF;

static TURF: Block = Block::named("turf");

const AMP: i32 = 6;
const SOIL: i32 = 4;

pub fn spawn_block(seed: u64) -> BlockPos {
    for r in 0..32i32 {
        for x in -r..=r {
            for z in -r..=r {
                if x.abs() != r && z.abs() != r {
                    continue;
                }
                let h = column_height(seed, x, HALF, z);
                if h >= 1 {
                    return [x, HALF + h, z].into();
                }
            }
        }
    }
    [0, HALF, 0].into()
}

fn column_height(seed: u64, x: i32, y: i32, z: i32) -> i32 {
    let m = x.abs().max(y.abs()).max(z.abs()).max(1);
    let (x, y, z) = (x.saturating_mul(HALF) / m, y.saturating_mul(HALF) / m, z.saturating_mul(HALF) / m);
    let n = fbm3(fixed::seed32(seed, 0xC0BE), x.saturating_mul(16), y.saturating_mul(16), z.saturating_mul(16));
    (n / (fixed::ONE / AMP)).clamp(-AMP, AMP)
}

/// Octaves of `perlin3`, each twice as fine and half as strong, brought into the same range as `fbm`.
fn fbm3(seed: u32, x: i32, y: i32, z: i32) -> i32 {
    let (mut sum, mut norm, scale) = (0i32, 0i32, 48 * 16);
    for o in 0..3u32 {
        let amp = fixed::ONE >> o;
        let s = (scale >> o).max(1);
        let n = (fixed::perlin3(seed.wrapping_add(o * 7919), x, y, z, s, s, s) * 2867) >> 12;
        sum += (n * amp) >> 12;
        norm += amp;
    }
    if norm == 0 { 0 } else { sum * fixed::ONE / norm }
}

struct Face {
    dist: i32,
    axis: i32,
    sign: i32,
    u: i32,
    v: i32,
}

fn face_at(x: i32, y: i32, z: i32) -> Face {
    let (ax, ay, az) = (x.abs(), y.abs(), z.abs());
    if ay >= ax && ay >= az {
        Face { dist: ay, axis: 1, sign: y.signum(), u: x, v: z }
    } else if ax >= az {
        Face { dist: ax, axis: 0, sign: x.signum(), u: z, v: y }
    } else {
        Face { dist: az, axis: 2, sign: z.signum(), u: x, v: y }
    }
}

fn surface_point(f: &Face) -> (i32, i32, i32) {
    let s = if f.sign < 0 { -HALF } else { HALF };
    match f.axis {
        0 => (s, f.v, f.u),
        1 => (f.u, s, f.v),
        _ => (f.u, f.v, s),
    }
}

fn turf(face: &Face) -> u32 {
    let name = match (face.axis, face.sign < 0) {
        (0, false) => "east",
        (0, true) => "west",
        (1, true) => "down",
        (2, false) => "south",
        (2, true) => "north",
        _ => "up",
    };
    TURF.with(&[("face", name)])
}

fn abs_floor(c: i32) -> i32 {
    if c >= 0 {
        c
    } else if c <= -15 {
        -(c + 15)
    } else {
        0
    }
}

fn abs_ceil(c: i32) -> i32 {
    c.abs().max((c + 15).abs())
}

pub fn fill(g: &mut Gen) {
    let o = g.origin();
    let near = abs_floor(o.x).max(abs_floor(o.y)).max(abs_floor(o.z));
    let far = abs_ceil(o.x).max(abs_ceil(o.y)).max(abs_ceil(o.z));
    if near > HALF + AMP + 2 {
        return;
    }
    let stone = STONE.id();
    if far < HALF - AMP - SOIL {
        for z in 0..16 {
            for y in 0..16 {
                for x in 0..16 {
                    g.set(x, y, z, stone);
                }
            }
        }
        return;
    }
    let (dirt, sand, water) = (DIRT.id(), SAND.id(), WATER.id());
    let seed = g.seed();
    for z in 0..16 {
        for y in 0..16 {
            for x in 0..16 {
                let (wx, wy, wz) = (o.x + x as i32, o.y + y as i32, o.z + z as i32);
                let face = face_at(wx, wy, wz);
                let (sx, sy, sz) = surface_point(&face);
                let h = column_height(seed, sx, sy, sz);
                let top = HALF + h;
                let block = if face.dist > top {
                    if h < 0 && face.dist <= HALF { water } else { 0 }
                } else if face.dist == top && h >= 0 {
                    turf(&face)
                } else if face.dist == top {
                    sand
                } else if face.dist > top - SOIL {
                    dirt
                } else {
                    stone
                };
                if block != 0 {
                    g.set(x, y, z, block);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn height_stays_in_range_and_repeats() {
        let h = column_height(7, 3, HALF, -4);
        assert!((-AMP..=AMP).contains(&h));
        assert_eq!(h, column_height(7, 3, HALF, -4));
        let edge = column_height(7, HALF, HALF, 0);
        let beside = column_height(7, HALF, HALF - 1, 0);
        assert!((edge - beside).abs() <= 1, "edge {edge} beside {beside}");
    }
}
