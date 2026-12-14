//! Inward pull of a rounded cube. The field is the gradient of a power-2.5 norm on the
//! coordinates past an inset of `TURN`, so a face is flat and an edge bends over about 12 blocks.
//! Above the build, the pull rounds toward the center and then fades out.

/// Blocks across the cube. The half-width, the bend and the sky all follow from this.
pub const ACROSS: i32 = 1024;
pub const HALF: i32 = ACROSS / 2;
pub const TURN: f64 = 12.0;
/// Room above a face for the overworld's mountains and some sky, in blocks.
pub const SKY: i32 = 320;
/// Chebyshev distance of the build top. Past this the pull becomes radial, then fades.
pub const BUILD_TOP: f64 = (HALF + SKY) as f64;
const FADE: f64 = 120.0;
const CORNER_GAP: f64 = 20.0;

/// Distance from the origin where the pull has finished fading, along the axis that reaches farthest.
pub fn fade_end() -> f64 {
    3.0_f64.sqrt() * BUILD_TOP + CORNER_GAP + FADE
}
const POWER_M1: f64 = 1.5;

pub fn pull(x: f64, y: f64, z: f64) -> Option<[f64; 3]> {
    let level = x.abs().max(y.abs()).max(z.abs());
    let boxed = box_pull(x, y, z);
    if level <= BUILD_TOP {
        return boxed;
    }
    let distance = (x * x + y * y + z * z).sqrt();
    if distance < 1e-8 {
        return boxed;
    }
    let radial = [-x / distance, -y / distance, -z / distance];
    let exosphere = 3.0_f64.sqrt() * BUILD_TOP + CORNER_GAP;
    if distance >= exosphere {
        let t = ((distance - exosphere) / FADE).clamp(0.0, 1.0);
        let share = 1.0 - t * t * (3.0 - 2.0 * t);
        return (share > 1e-4).then_some([radial[0] * share, radial[1] * share, radial[2] * share]);
    }
    let span = exosphere * level / distance - BUILD_TOP;
    let t = if span.abs() < 1e-6 { 1.0 } else { ((level - BUILD_TOP) / span).clamp(0.0, 1.0) };
    let b = boxed.unwrap_or(radial);
    let mix = [b[0] * (1.0 - t) + radial[0] * t, b[1] * (1.0 - t) + radial[1] * t, b[2] * (1.0 - t) + radial[2] * t];
    let len = (mix[0] * mix[0] + mix[1] * mix[1] + mix[2] * mix[2]).sqrt();
    (len > 1e-8).then_some([mix[0] / len, mix[1] / len, mix[2] / len])
}

fn box_pull(x: f64, y: f64, z: f64) -> Option<[f64; 3]> {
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
    fn the_bend_is_continuous() {
        let r = f64::from(HALF);
        let mut prev = pull(r, r - 48.0, 0.0).unwrap();
        for i in 1..=96 {
            let y = r - 48.0 + f64::from(i);
            let now = pull(r, y, 0.0).unwrap();
            let dot = (0..3).map(|k| prev[k] * now[k]).sum::<f64>();
            assert!(dot > 0.98, "step {i} jumped: {prev:?} -> {now:?}");
            prev = now;
        }
        assert!(pull(0.0, 0.0, 0.0).unwrap()[1] < 0.0);
    }

    #[test]
    fn space_rounds_toward_the_center_and_fades() {
        let top = BUILD_TOP;
        let on_top = pull(0.0, top, 0.0).unwrap();
        near(on_top, [0.0, -1.0, 0.0]);
        let mut prev = pull(top, top * 0.2, 0.0).unwrap();
        for i in 1..=30 {
            let x = top + f64::from(i) * 10.0;
            let y = top * 0.2;
            let now = match pull(x, y, 0.0) {
                Some(v) => v,
                None => panic!("pull ended at step {i}"),
            };
            let (n0, n1) = (len(prev).max(1e-8), len(now).max(1e-8));
            let dot = (0..3).map(|k| prev[k] / n0 * now[k] / n1).sum::<f64>();
            assert!(dot > 0.98, "step {i} jumped: {prev:?} -> {now:?}");
            if len(now) < 0.98 {
                assert!(len(now) <= len(prev) + 1e-6, "fade went back up");
            }
            prev = now;
        }
        let exo = 3.0_f64.sqrt() * top + CORNER_GAP;
        let at = pull(0.0, exo, 0.0).unwrap();
        let mid = pull(0.0, exo + FADE * 0.5, 0.0).unwrap();
        assert!((len(at) - 1.0).abs() < 0.05, "exosphere {at:?}");
        assert!(len(mid) < 0.6 && len(mid) > 0.05, "halfway {mid:?}");
        assert!(pull(0.0, exo + FADE, 0.0).is_none());
    }
}
