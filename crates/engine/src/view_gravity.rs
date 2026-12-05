//! Face shade and the sun, for a dimension that supplies `down`.
//!
//! A dimension without one never asks: its shade table and its sun stay as they are. With one,
//! a single sun turns about the diagonal `(1, 1, 1)`, the way Cubism lights a cube. Every face
//! gets the same day, a sixth of a turn apart, and noon stands about 54.7° up rather than overhead.

use glam::{Mat3, Vec3};

/// The sun at noon over `+Y`, the direction it turns toward, and the axis it turns about.
pub fn sun_u() -> Vec3 {
    Vec3::new(-1.0, 2.0, -1.0).normalize()
}
pub fn sun_v() -> Vec3 {
    Vec3::new(-1.0, 0.0, 1.0).normalize()
}
pub fn sun_axis() -> Vec3 {
    Vec3::ONE.normalize()
}

/// Columns are east, up and north. `+Y` is the identity, so `±X` stay at 0.6 and `±Z` at 0.8.
pub fn shade_frame(up: Vec3) -> Mat3 {
    let up = if up.length_squared() < 1e-12 { Vec3::Y } else { up.normalize() };
    if up.y > 1.0 - 1e-5 {
        return Mat3::IDENTITY;
    }
    let hint = if up.z.abs() < 0.9 { Vec3::Z } else { Vec3::Y };
    let east = up.cross(hint).normalize();
    let north = east.cross(up);
    Mat3::from_cols(east, up, north)
}

/// `SHADE` for any unit normal: `+Y` 1, `−Y` 0.5, `±X` 0.6, `±Z` 0.8.
pub fn normal_shade(n: Vec3) -> f32 {
    let y = if n.y > 0.0 { 1.0 } else { 0.5 };
    n.x * n.x * 0.6 + n.z * n.z * 0.8 + n.y * n.y * y
}

/// [`normal_shade`] where `up` plays the part of `+Y`.
pub fn normal_shade_up(n: Vec3, up: Vec3) -> f32 {
    let f = shade_frame(up);
    let local = Vec3::new(n.dot(f.x_axis), n.dot(f.y_axis), n.dot(f.z_axis));
    normal_shade(local)
}

/// The sun at an eased day turn (`0` sunrise, `0.25` noon). Noon over `+Y` is [`sun_u`].
pub fn cube_sun(turn: f64) -> Vec3 {
    let a = ((turn - 0.25) * std::f64::consts::TAU) as f32;
    a.cos() * sun_u() + a.sin() * sun_v()
}

/// Turns to add so local noon is when [`cube_sun`] is highest over `up`. Zero at `+Y`.
pub fn solar_phase(up: Vec3) -> f32 {
    let up = if up.length_squared() < 1e-12 { Vec3::Y } else { up.normalize() };
    let phase = up.dot(sun_v()).atan2(up.dot(sun_u()));
    (-phase / std::f32::consts::TAU).rem_euclid(1.0)
}

/// The day turn a place with this `up` is living through.
pub fn local_turn(turn: f64, up: Vec3) -> f64 {
    (turn + f64::from(solar_phase(up))).rem_euclid(1.0)
}

/// Vanilla's sky, whose noon lies on `+Y`, carried onto the cube's sun.
pub fn celestial() -> Mat3 {
    Mat3::from_cols(-sun_v(), sun_u(), sun_axis())
}

/// `FACE_DIRS` index of the nearest axis of `up` (`0` is `−X`).
pub fn up_axis(up: Vec3) -> usize {
    let up = if up.length_squared() < 1e-12 { Vec3::Y } else { up.normalize() };
    let a = up.abs();
    if a.y >= a.x && a.y >= a.z {
        if up.y >= 0.0 { 3 } else { 2 }
    } else if a.x >= a.z {
        if up.x >= 0.0 { 1 } else { 0 }
    } else if up.z >= 0.0 {
        5
    } else {
        4
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const AXES: [Vec3; 6] = [Vec3::NEG_X, Vec3::X, Vec3::NEG_Y, Vec3::Y, Vec3::NEG_Z, Vec3::Z];
    const TABLE: [f32; 6] = [0.6, 0.6, 0.5, 1.0, 0.8, 0.8];

    fn near(a: f32, b: f32) {
        assert!((a - b).abs() < 1e-5, "{a} != {b}");
    }

    #[test]
    fn y_up_shade_is_the_old_table() {
        assert_eq!(shade_frame(Vec3::Y), Mat3::IDENTITY);
        for (n, want) in AXES.into_iter().zip(TABLE) {
            near(normal_shade(n), want);
            near(normal_shade_up(n, Vec3::Y), want);
            near(normal_shade_up(n, Vec3::Y * 4.0), want);
        }
    }

    #[test]
    fn outward_faces_are_fully_lit_on_every_side() {
        for up in AXES {
            near(normal_shade_up(up, up), 1.0);
            near(normal_shade_up(-up, up), 0.5);
            let side: f32 = AXES
                .into_iter()
                .filter(|n| n.dot(up).abs() < 0.5)
                .map(|n| normal_shade_up(n, up))
                .sum();
            // Two at 0.6 and two at 0.8.
            near(side, 0.6 * 2.0 + 0.8 * 2.0);
        }
    }

    #[test]
    fn the_sun_turns_about_the_diagonal_and_noon_matches() {
        let noon = cube_sun(0.25);
        assert!((noon - sun_u()).length() < 1e-5, "{noon}");
        assert!((celestial() * Vec3::Y - sun_u()).length() < 1e-5);
        assert!((celestial() * Vec3::X - cube_sun(0.0)).length() < 1e-5);
        assert!(cube_sun(0.25).dot(sun_axis()).abs() < 1e-5);
        let peak = noon.dot(Vec3::Y);
        assert!((peak - 2.0 / 6.0_f32.sqrt()).abs() < 1e-5, "{peak}");
        assert!(peak < 0.82 && peak > 0.8);
    }

    #[test]
    fn each_face_has_its_own_noon_a_sixth_of_a_day_apart() {
        let mut phase = AXES.map(solar_phase);
        near(phase[3], 0.0);
        near(phase[2], 0.5);
        phase.sort_by(f32::total_cmp);
        for (i, p) in phase.into_iter().enumerate() {
            near(p, i as f32 / 6.0);
        }
        for up in AXES {
            let at = 0.25 - f64::from(solar_phase(up));
            let elev = cube_sun(at).dot(up);
            let best = (0..24)
                .map(|k| cube_sun(k as f64 / 24.0).dot(up))
                .fold(0.0_f32, f32::max);
            near(elev, best);
            assert!(elev > 0.8, "{up} noon only {elev}");
        }
    }
}
