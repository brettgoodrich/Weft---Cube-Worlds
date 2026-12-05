//! Directional shade and daylight measured from a local up. With up equal to +Y the numbers are
//! vanilla's: the six faces are 0.6, 0.6, 0.5, 1, 0.8, 0.8, and daylight is the sun's height.

use glam::{DVec3, IVec3, Vec3};

use crate::content::Content;

/// Shade of unit `normal` when `up` is the bright direction.
pub fn face_shade(normal: Vec3, up: Vec3) -> f32 {
    let up = if up.length_squared() < 1e-8 { Vec3::Y } else { up.normalize() };
    let hint = if up.y.abs() > 0.9 { Vec3::X } else { Vec3::Y };
    let east = (hint - up * hint.dot(up)).normalize();
    let north = east.cross(up);
    let x = normal.dot(east);
    let y = normal.dot(up);
    let z = normal.dot(north);
    x * x * 0.6 + z * z * 0.8 + y * y * if y > 0.0 { 1.0 } else { 0.5 }
}

/// Vanilla's daylight from the sun's height above the horizon, -1..1.
pub fn daylight_from_elevation(height: f32) -> f32 {
    (height * 2.0 + 0.5).clamp(0.0, 1.0)
}

/// `FACE_DIRS` index of the up axis at `p`. 3 is +Y.
pub fn up_axis(c: &Content, dim: u32, p: IVec3) -> usize {
    let at = p.as_dvec3() + DVec3::splat(0.5);
    let down = c
        .gravity_at(dim, at)
        .and_then(crate::physics::gravity_axis)
        .unwrap_or(DVec3::NEG_Y);
    crate::world::light::axis_index(-down)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vanilla_faces_when_up_is_y() {
        let want = [0.6, 0.6, 0.5, 1.0, 0.8, 0.8];
        let axes = [Vec3::NEG_X, Vec3::X, Vec3::NEG_Y, Vec3::Y, Vec3::NEG_Z, Vec3::Z];
        for (i, n) in axes.into_iter().enumerate() {
            let s = face_shade(n, Vec3::Y);
            assert!((s - want[i]).abs() < 1e-5, "face {i}: {s}");
        }
    }

    #[test]
    fn the_outward_face_is_fully_bright() {
        for up in [Vec3::X, Vec3::NEG_X, Vec3::Y, Vec3::NEG_Y, Vec3::Z, Vec3::NEG_Z] {
            assert!((face_shade(up, up) - 1.0).abs() < 1e-5, "{up}");
            assert!((face_shade(-up, up) - 0.5).abs() < 1e-5, "inward {up}");
        }
    }

    #[test]
    fn daylight_tracks_the_sun() {
        assert!((daylight_from_elevation(1.0) - 1.0).abs() < 1e-6);
        assert!((daylight_from_elevation(0.0) - 0.5).abs() < 1e-6);
        assert!((daylight_from_elevation(-1.0) - 0.0).abs() < 1e-6);
        assert!((daylight_from_elevation(-0.25) - 0.0).abs() < 1e-6);
    }
}
