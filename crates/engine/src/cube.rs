//! A rounded cube of half-size `half`: flat faces and a bend of [`TURN`] blocks, the same shape
//! as the planet's gravity. Altitude is the level of that shape, and the surface maps onto a
//! sphere of equal area so one noise field covers all six faces.

use std::cell::Cell;

use weft_noise::fixed::{self, ONE};

/// Blocks the pull turns over an edge.
pub const TURN: i32 = 12;
/// Faces whose noise is mixed this close to an edge, in blocks.
pub const BLEND: i32 = 16;

const Q: i32 = 16;

thread_local! {
    static HALF: Cell<Option<i32>> = const { Cell::new(None) };
    static FACE: Cell<Option<u8>> = const { Cell::new(None) };
    static COLUMN: Cell<Option<Col>> = const { Cell::new(None) };
}

#[derive(Clone, Copy)]
struct Col {
    origin_u: i32,
    origin_v: i32,
    surf: [i32; 3],
    sphere: [i32; 3],
    tu: [i32; 3],
    tv: [i32; 3],
    half: i32,
}

/// `half` while a cube dimension is being generated.
pub fn active_half() -> Option<i32> {
    HALF.with(|c| c.get())
}

pub fn active_face() -> Option<u8> {
    FACE.with(|c| c.get())
}

/// Face-local coordinates for `column` and `read` while `f` runs.
pub fn with_face<T>(face: u8, f: impl FnOnce() -> T) -> T {
    let prev = active_face();
    FACE.with(|c| c.set(Some(face)));
    struct Restore(Option<u8>);
    impl Drop for Restore {
        fn drop(&mut self) {
            FACE.with(|c| c.set(self.0));
        }
    }
    let _restore = Restore(prev);
    f()
}

pub fn with_half<T>(half: i32, f: impl FnOnce() -> T) -> T {
    HALF.with(|c| c.set(Some(half)));
    struct Clear;
    impl Drop for Clear {
        fn drop(&mut self) {
            HALF.with(|c| c.set(None));
        }
    }
    let _clear = Clear;
    f()
}

/// Run `f` while 2D noise is sampled on this column's sphere.
pub fn with_column<T>(col: Surface, f: impl FnOnce() -> T) -> T {
    let placed = Col { origin_u: 0, origin_v: 0, surf: col.surf, sphere: col.sphere, tu: col.tu, tv: col.tv, half: col.half };
    COLUMN.with(|c| c.set(Some(placed)));
    struct Clear;
    impl Drop for Clear {
        fn drop(&mut self) {
            COLUMN.with(|c| c.set(None));
            fixed::clear_chart();
        }
    }
    fixed::set_chart(chart_map);
    let _clear = Clear;
    f()
}

fn chart_map(x: i32, z: i32) -> [i32; 3] {
    let Some(c) = COLUMN.with(|c| c.get()) else { return [x, 0, z] };
    let (du, dv) = (x - c.origin_u, z - c.origin_v);
    if du == 0 && dv == 0 {
        return c.sphere;
    }
    let shift = |axis: usize| c.surf[axis] + ((du as i64 * c.tu[axis] as i64 + dv as i64 * c.tv[axis] as i64) / ONE as i64) as i32;
    sphere_of(project_to_surface([shift(0), shift(1), shift(2)], c.half), c.half)
}

/// Where a block sits on the cube.
#[derive(Clone, Copy)]
pub struct Surface {
    pub half: i32,
    /// Altitude in blocks, the stand-in for y.
    pub altitude: i32,
    /// Surface point in Q4.
    pub surf: [i32; 3],
    /// Equal-area sphere point in Q4.
    pub sphere: [i32; 3],
    /// Tangent frame, Q12 units.
    pub tu: [i32; 3],
    pub tv: [i32; 3],
    /// Dominant face, 0 +X, 1 −X, 2 +Y, 3 −Y, 4 +Z, 5 −Z.
    pub face: u8,
    /// Tangent coordinates of the surface, in blocks.
    pub chart: [i32; 2],
}

pub fn project(x: i32, y: i32, z: i32, half: i32) -> Surface {
    let p = [x * Q, y * Q, z * Q];
    let surf = project_to_surface(p, half);
    let altitude = face_radius(p) - half * Q;
    let (tu, tv) = tangents(surf, half);
    let face = dominant(surf);
    let (u, _, v) = to_local(face, surf[0], surf[1], surf[2]);
    Surface {
        half,
        altitude: altitude.div_euclid(Q),
        surf,
        sphere: sphere_of(surf, half),
        tu,
        tv,
        face,
        chart: [u.div_euclid(Q), v.div_euclid(Q)],
    }
}

/// World block for face-local `(u, up, v)`, `up` an altitude in blocks. Flat faces only; structures
/// stay off the bend, where this is the face plane.
pub fn chart_block(face: u8, x: i32, y: i32, z: i32) -> (i32, i32) {
    let (u, _, v) = to_local(face, x, y, z);
    (u, v)
}

pub fn face_to_world(face: u8, u: i32, up: i32, v: i32, half: i32) -> [i32; 3] {
    let y = half + up;
    match face {
        0 => [y, -v, u],
        1 => [-y, v, u],
        2 => [u, y, v],
        3 => [u, -y, -v],
        4 => [u, v, y],
        _ => [u, -v, -y],
    }
}

/// A turn taking model up to this face's outward axis.
pub fn face_turn(face: u8) -> weft_abi::Turn {
    let up = match face {
        0 => 1,
        1 => 0,
        2 => 3,
        3 => 2,
        4 => 5,
        _ => 4,
    };
    let east = match up {
        0 | 1 => 3,
        _ => 1,
    };
    weft_abi::Turn { east, up }
}

/// Sample `noise` in each nearby face's frame (its y axis along that face's up) and blend within
/// [`BLEND`] blocks of an edge.
pub fn blend_faces(x: i32, y: i32, z: i32, mut noise: impl FnMut(i32, i32, i32) -> (i32, i32)) -> (i32, i32) {
    let ax = [x.abs(), y.abs(), z.abs()];
    let largest = ax[0].max(ax[1]).max(ax[2]);
    let mut sum = [0i64; 2];
    let mut weights = 0i64;
    for (axis, &abs) in ax.iter().enumerate() {
        let weight = BLEND - (largest - abs);
        if weight <= 0 {
            continue;
        }
        let positive = match axis {
            0 => x >= 0,
            1 => y >= 0,
            _ => z >= 0,
        };
        let face = (axis * 2 + if positive { 0 } else { 1 }) as u8;
        let (u, up, v) = to_local(face, x * Q, y * Q, z * Q);
        let n = noise(u.div_euclid(Q), up.div_euclid(Q), v.div_euclid(Q));
        sum[0] += n.0 as i64 * weight as i64;
        sum[1] += n.1 as i64 * weight as i64;
        weights += weight as i64;
    }
    if weights == 0 { noise(x, y, z) } else { ((sum[0] / weights) as i32, (sum[1] / weights) as i32) }
}

fn dominant(p: [i32; 3]) -> u8 {
    let a = p.map(|v| v.abs());
    let axis = if a[1] >= a[0] && a[1] >= a[2] {
        1
    } else if a[0] >= a[2] {
        0
    } else {
        2
    };
    (axis * 2 + if p[axis] >= 0 { 0 } else { 1 }) as u8
}

fn to_local(face: u8, x: i32, y: i32, z: i32) -> (i32, i32, i32) {
    match face {
        0 => (z, x, -y),
        1 => (z, -x, y),
        2 => (x, y, z),
        3 => (x, -y, -z),
        4 => (x, z, y),
        _ => (x, -z, -y),
    }
}

fn face_radius(p: [i32; 3]) -> i32 {
    let (ax, ay, az) = (p[0].abs(), p[1].abs(), p[2].abs());
    let max = ax.max(ay).max(az);
    let radius = TURN * Q;
    let mid = ax.max(ay).min(az.max(ax.min(ay)));
    if mid <= max - radius {
        return max;
    }
    if power(ax as u64) + power(ay as u64) + power(az as u64) <= power(radius as u64) {
        return max;
    }
    core_of(ax, ay, az, radius) + radius
}

fn core_of(ax: i32, ay: i32, az: i32, radius: i32) -> i32 {
    let max = ax.max(ay).max(az);
    let mut lo = (max - radius).max(0);
    let mut hi = max;
    let target = power(radius as u64);
    for _ in 0..24 {
        let mid = (lo + hi) / 2;
        let d = |v: i32| power((v - mid).max(0) as u64);
        if d(ax) + d(ay) + d(az) > target { lo = mid } else { hi = mid }
    }
    (lo + hi) / 2
}

fn project_to_surface(p: [i32; 3], half: i32) -> [i32; 3] {
    let inset = (half - TURN) * Q;
    let clamp = |v: i32| v.clamp(-inset, inset);
    let q = [clamp(p[0]), clamp(p[1]), clamp(p[2])];
    let e = [p[0] - q[0], p[1] - q[1], p[2] - q[2]];
    if e == [0; 3] {
        let face = dominant(p);
        let mut s = p;
        let axis = (face / 2) as usize;
        s[axis] = if face.is_multiple_of(2) { half * Q } else { -half * Q };
        return s;
    }
    let target = power((TURN * Q) as u64);
    let mut lo = 0i64;
    let mut hi = 1i64 << 24;
    for _ in 0..24 {
        let mid = (lo + hi) / 2;
        let sum = e
            .iter()
            .map(|&v| power((v.abs() as i64 * mid / (1 << 16)).max(0) as u64))
            .sum::<u128>();
        if sum < target { lo = mid } else { hi = mid }
    }
    let s = lo;
    [q[0] + (e[0] as i64 * s / (1 << 16)) as i32, q[1] + (e[1] as i64 * s / (1 << 16)) as i32, q[2] + (e[2] as i64 * s / (1 << 16)) as i32]
}

fn tangents(surf: [i32; 3], half: i32) -> ([i32; 3], [i32; 3]) {
    let ax = surf.map(|v| v.abs());
    let largest = ax[0].max(ax[1]).max(ax[2]);
    let mut tu = [0i64; 3];
    let mut weights = 0i64;
    for axis in 0..3 {
        let weight = (BLEND * Q) - (largest - ax[axis]);
        if weight <= 0 {
            continue;
        }
        let face = (axis * 2 + if surf[axis] >= 0 { 0 } else { 1 }) as u8;
        let (a, _) = face_axes(face);
        for i in 0..3 {
            tu[i] += a[i] as i64 * weight as i64;
        }
        weights += weight as i64;
    }
    if weights == 0 {
        return face_axes(dominant(surf));
    }
    let n = normal(surf, half);
    let mut t1 = [0i32; 3];
    for i in 0..3 {
        t1[i] = (tu[i] / weights) as i32;
    }
    let along = dot(t1, n);
    for i in 0..3 {
        t1[i] -= (along as i64 * n[i] as i64 / ONE as i64) as i32;
    }
    let t1 = unit(t1);
    (t1, unit(cross(n, t1)))
}

fn face_axes(face: u8) -> ([i32; 3], [i32; 3]) {
    let u = match face {
        0 | 1 => [0, 0, ONE],
        4 | 5 => [ONE, 0, 0],
        _ => [ONE, 0, 0],
    };
    let v = match face {
        0 => [0, -ONE, 0],
        1 => [0, ONE, 0],
        3 | 5 => [0, 0, -ONE],
        4 => [0, ONE, 0],
        _ => [0, 0, ONE],
    };
    (u, v)
}

fn normal(surf: [i32; 3], half: i32) -> [i32; 3] {
    let inset = (half - TURN) * Q;
    let excess = |v: i32| {
        let a = v.abs() - inset;
        if a <= 0 { 0 } else { a }
    };
    let g = |v: i32| {
        let e = excess(v) as u64;
        let mag = isqrt_u128(e as u128 * e as u128 * e as u128) as i64;
        if v >= 0 { mag } else { -mag }
    };
    unit([g(surf[0]) as i32, g(surf[1]) as i32, g(surf[2]) as i32])
}

fn sphere_of(surf: [i32; 3], half: i32) -> [i32; 3] {
    let face = dominant(surf);
    let (u, up, v) = to_local(face, surf[0], surf[1], surf[2]);
    let major = up.abs().max(1);
    let a = (u as i64 * 4096 / major as i64).clamp(-4096, 4096) as i32;
    let b = (v as i64 * 4096 / major as i64).clamp(-4096, 4096) as i32;
    let (wu, wv) = (cobe(a, b), cobe(b, a));
    let local = unit3(wu, 4096, wv);
    let radius = sphere_radius_q4(half);
    let scaled = local.map(|c| (c as i64 * radius as i64 / 4096) as i32);
    from_local(face, scaled[0], scaled[1], scaled[2])
}

fn from_local(face: u8, u: i32, up: i32, v: i32) -> [i32; 3] {
    match face {
        0 => [up, -v, u],
        1 => [-up, v, u],
        2 => [u, up, v],
        3 => [u, -up, -v],
        4 => [u, v, up],
        _ => [u, -v, -up],
    }
}

fn cobe(a: i32, b: i32) -> i32 {
    // Q20 throughout, back to Q12 at the end. Coefficients are the COBE fit, four decimals.
    let (a, b) = ((a as i128) << 8, (b as i128) << 8);
    let one = 1i128 << 20;
    let a2 = (a * a) >> 20;
    let b2 = (b * b) >> 20;
    let a3 = (a2 * a) >> 20;
    let a4 = (a2 * a2) >> 20;
    let b4 = (b2 * b2) >> 20;
    let a2b2 = (a2 * b2) >> 20;
    let lam = 759_168i128;
    let poly = (-98_671 * a2 + 28_941 * b2 - 65_326 * a4 + 42_887 * a2b2 + 35_861 * b4) >> 20;
    let extra = ((((one - a2) * a) >> 20) * poly) >> 20;
    let linear = (lam * a + (one - lam) * a3) >> 20;
    ((linear + extra) >> 8).clamp(-4096, 4096) as i32
}

pub fn sphere_radius_q4(half: i32) -> i32 {
    let h = half as u128;
    let num = h * h * 256 * 6 * 100_000_000;
    isqrt_u128(num / 314_159_265) as i32
}

/// `(x/16)^2.5` for a Q4 `x`, as an integer comparable with itself.
fn power(x: u64) -> u128 {
    if x == 0 {
        return 0;
    }
    let root = isqrt_u128((x as u128) << 16);
    (x as u128 * x as u128) * root / (1024 * 256)
}

fn dot(a: [i32; 3], b: [i32; 3]) -> i32 {
    ((a[0] as i64 * b[0] as i64 + a[1] as i64 * b[1] as i64 + a[2] as i64 * b[2] as i64) / ONE as i64) as i32
}

fn cross(a: [i32; 3], b: [i32; 3]) -> [i32; 3] {
    let c = |i, j| a[i] as i64 * b[j] as i64 - a[j] as i64 * b[i] as i64;
    [(c(1, 2) / ONE as i64) as i32, (c(2, 0) / ONE as i64) as i32, (c(0, 1) / ONE as i64) as i32]
}

fn unit(v: [i32; 3]) -> [i32; 3] {
    let len = isqrt_u128(v.iter().map(|&c| c as i128 * c as i128).sum::<i128>() as u128).max(1);
    v.map(|c| (c as i128 * ONE as i128 / len as i128) as i32)
}

fn unit3(x: i32, y: i32, z: i32) -> [i32; 3] {
    let len = isqrt_u128((x as i128 * x as i128 + y as i128 * y as i128 + z as i128 * z as i128) as u128).max(1);
    [x, y, z].map(|c| (c as i128 * 4096 / len as i128) as i32)
}

fn isqrt_u128(n: u128) -> u128 {
    if n == 0 {
        return 0;
    }
    let mut x = 1u128 << ((127 - n.leading_zeros()) / 2 + 1);
    loop {
        let y = (x + n / x) >> 1;
        if y >= x {
            return x;
        }
        x = y;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn altitude_is_exact_on_a_face_and_repeats() {
        let half = 512;
        let at = |x, y, z| project(x, y, z, half).altitude;
        assert_eq!(at(0, half, 0), 0);
        assert_eq!(at(0, half + 40, 3), 40);
        assert_eq!(at(0, half - 7, 0), -7);
        assert_eq!(at(-half, 4, -2), 0);
        assert_eq!(at(3, -half - 5, 1), 5);
        assert_eq!(at(10, half + 2, -4), at(10, half + 2, -4));
    }

    #[test]
    fn the_surface_meets_across_every_edge_and_corner() {
        let half = 400;
        let edge = [(half, half, 0), (half, -half, 0), (0, half, half), (0, half, -half), (half, 0, half), (-half, 0, -half)];
        for (x, y, z) in edge {
            let a = project(x, y, z, half);
            let b = project(x - x.signum(), y - y.signum(), z - z.signum(), half);
            let d = a
                .sphere
                .iter()
                .zip(b.sphere)
                .map(|(p, q)| (p - q).abs())
                .max()
                .unwrap();
            assert!(d <= 48, "edge ({x},{y},{z}) sphere jumped {d}");
            assert!((a.altitude - b.altitude).abs() <= 1, "altitude {} vs {}", a.altitude, b.altitude);
        }
        let corner = project(half, half, half, half);
        let beside = project(half - 1, half, half, half);
        let d = corner
            .sphere
            .iter()
            .zip(beside.sphere)
            .map(|(p, q)| (p - q).abs())
            .max()
            .unwrap();
        assert!(d <= 64, "corner jumped {d}");
    }

    #[test]
    fn the_middle_of_a_face_maps_straight_out() {
        let half = 480;
        let s = project(0, half, 0, half).sphere;
        let r = sphere_radius_q4(half);
        assert!((s[0]).abs() < 4 && s[2].abs() < 4 && (s[1] - r).abs() < 4, "{s:?} radius {r}");
    }

    #[test]
    fn sphere_area_stays_within_a_few_percent() {
        let half = 480;
        let mut areas = Vec::new();
        let mut inner = Vec::new();
        let mut stretch = 1.0f64;
        let n = 24i32;
        let h = (2 * half) / n;
        for i in 0..n {
            for j in 0..n {
                let u0 = -half + (2 * half * i) / n;
                let v0 = -half + (2 * half * j) / n;
                let p = |u, v| project(u, half, v, half).sphere;
                let (a, b, c) = (p(u0, v0), p(u0 + h, v0), p(u0, v0 + h));
                let vx = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
                let vy = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
                let cross = [
                    vx[1] as i64 * vy[2] as i64 - vx[2] as i64 * vy[1] as i64,
                    vx[2] as i64 * vy[0] as i64 - vx[0] as i64 * vy[2] as i64,
                    vx[0] as i64 * vy[1] as i64 - vx[1] as i64 * vy[0] as i64,
                ];
                let area = isqrt_u128(cross.iter().map(|c| (c * c) as u128).sum()) as f64;
                let lx = isqrt_u128(vx.iter().map(|c| (c * c) as i128 as u128).sum()) as f64;
                let ly = isqrt_u128(vy.iter().map(|c| (c * c) as i128 as u128).sum()) as f64;
                let dot = vx
                    .iter()
                    .zip(vy)
                    .map(|(p, q)| *p as f64 * q as f64)
                    .sum::<f64>();
                let disc = ((lx * lx - ly * ly).powi(2) + 4.0 * dot * dot).sqrt();
                let smax = ((lx * lx + ly * ly + disc) / 2.0).max(0.0).sqrt();
                let smin = ((lx * lx + ly * ly - disc) / 2.0).max(0.0).sqrt();
                if smin > 1.0 {
                    stretch = stretch.max(smax / smin);
                }
                let scale = area / (h as f64 * h as f64);
                areas.push(scale);
                if u0.abs() < half - TURN - h && v0.abs() < half - TURN - h {
                    inner.push(scale);
                }
            }
        }
        let span = |xs: &[f64]| {
            let (lo, hi) = xs
                .iter()
                .fold((xs[0], xs[0]), |(a, b), &v| (a.min(v), b.max(v)));
            hi / lo
        };
        assert!(span(&inner) < 1.15, "flat face area {}", span(&inner));
        assert!(span(&areas) < 1.4, "with the bend {}", span(&areas));
        assert!(stretch < 2.0, "linear stretch {stretch}");
    }

    #[test]
    fn the_same_point_always_maps_the_same_way() {
        let a = project(120, 512, -40, 512);
        let b = project(120, 512, -40, 512);
        assert_eq!(a.altitude, b.altitude);
        assert_eq!(a.sphere, b.sphere);
        assert_eq!(a.surf, b.surf);
    }

    #[test]
    fn an_edge_blends_and_a_face_does_not() {
        let up_is_y = |x, y, _z| (y, x);
        assert_eq!(blend_faces(500, 4, 0, up_is_y), (500, 0));
        assert_eq!(blend_faces(2, 500, -6, up_is_y), (500, 2));
        let mixed = blend_faces(100, 100, 0, up_is_y);
        assert!(mixed.0 != 100 || mixed.1 != 100);
    }

    #[test]
    fn side_face_noise_frame_puts_up_on_y() {
        let (u, up, v) = to_local(0, 500 * Q, 3 * Q, 0);
        assert_eq!((u / Q, up / Q, v / Q), (0, 500, -3));
        let (u, up, v) = to_local(2, 4 * Q, 500 * Q, -2 * Q);
        assert_eq!((u / Q, up / Q, v / Q), (4, 500, -2));
    }
}
