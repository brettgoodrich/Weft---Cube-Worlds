//! Inward pull of a rounded cube. The field is the gradient of a power-2.5 norm on the
//! coordinates past an inset of `TURN`, so a face is flat and an edge bends over about 12 blocks.

use crate::HALF;

pub const TURN: f64 = 12.0;
/// Chebyshev distance past which nothing pulls.
pub const SPACE: i32 = HALF + 96;
const POWER_M1: f64 = 1.5;

pub fn pull(x: f64, y: f64, z: f64) -> Option<[f64; 3]> {
    if x.abs().max(y.abs()).max(z.abs()) > f64::from(SPACE) {
        return None;
    }
    let inset = f64::from(HALF) - TURN;
    let ix = (x.abs() - inset).max(0.0);
    let iy = (y.abs() - inset).max(0.0);
    let iz = (z.abs() - inset).max(0.0);
    let gx = sign(x) * ix.powf(POWER_M1);
    let gy = sign(y) * iy.powf(POWER_M1);
    let gz = sign(z) * iz.powf(POWER_M1);
    let len2 = gx * gx + gy * gy + gz * gz;
    if len2 < 1e-8 {
        return Some(nearest_inward(x, y, z));
    }
    let len = len2.sqrt();
    Some([-gx / len, -gy / len, -gz / len])
}

fn sign(v: f64) -> f64 {
    if v > 0.0 {
        1.0
    } else if v < 0.0 {
        -1.0
    } else {
        0.0
    }
}

fn inward(v: f64) -> f64 {
    if v > 0.0 {
        -1.0
    } else if v < 0.0 {
        1.0
    } else {
        -1.0
    }
}

fn nearest_inward(x: f64, y: f64, z: f64) -> [f64; 3] {
    let (ax, ay, az) = (x.abs(), y.abs(), z.abs());
    if ay >= ax && ay >= az {
        [0.0, inward(y), 0.0]
    } else if ax >= az {
        [inward(x), 0.0, 0.0]
    } else {
        [0.0, 0.0, inward(z)]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn len(v: [f64; 3]) -> f64 {
        (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt()
    }

    fn near(v: [f64; 3], want: [f64; 3]) {
        let d = (0..3)
            .map(|i| v[i] - want[i])
            .map(|e| e * e)
            .sum::<f64>()
            .sqrt();
        assert!(d < 1e-6, "{v:?} != {want:?}");
    }

    #[test]
    fn face_centers_point_inward() {
        let r = f64::from(HALF);
        near(pull(0.0, r, 0.0).unwrap(), [0.0, -1.0, 0.0]);
        near(pull(0.0, -r, 0.0).unwrap(), [0.0, 1.0, 0.0]);
        near(pull(r, 0.0, 0.0).unwrap(), [-1.0, 0.0, 0.0]);
        near(pull(-r, 0.0, 0.0).unwrap(), [1.0, 0.0, 0.0]);
        near(pull(0.0, 0.0, r).unwrap(), [0.0, 0.0, -1.0]);
        near(pull(0.0, 0.0, -r).unwrap(), [0.0, 0.0, 1.0]);
    }

    #[test]
    fn edges_and_corners_blend_and_stay_unit() {
        let r = f64::from(HALF);
        let edge = pull(r, r, 0.0).unwrap();
        near(edge, [-1.0 / 2.0_f64.sqrt(), -1.0 / 2.0_f64.sqrt(), 0.0]);
        assert!((len(edge) - 1.0).abs() < 1e-6);
        let corner = pull(r, r, r).unwrap();
        let s = 1.0 / 3.0_f64.sqrt();
        near(corner, [-s, -s, -s]);
        assert!((len(corner) - 1.0).abs() < 1e-6);
    }

    #[test]
    fn the_bend_is_continuous_and_space_is_empty() {
        let r = f64::from(HALF);
        let mut prev = pull(r, 0.0, 0.0).unwrap();
        for i in 1..=48 {
            let y = r * f64::from(i) / 48.0;
            let now = pull(r, y, 0.0).unwrap();
            let dot = (0..3).map(|k| prev[k] * now[k]).sum::<f64>();
            assert!(dot > 0.98, "step {i} jumped: {prev:?} -> {now:?}");
            prev = now;
        }
        assert!(pull(0.0, f64::from(SPACE) + 1.0, 0.0).is_none());
        assert!(pull(0.0, 0.0, 0.0).unwrap()[1] < 0.0);
    }
}
