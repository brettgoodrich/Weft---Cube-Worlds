//! Floor, then a quarter-circle of radius 12 into a gold wall. Gravity follows that arc.

use weft_sdk::*;

static DIM: Dimension = Dimension::named("sideways");
static STONE: Block = Block::named("base:stone");
static GOLD: Block = Block::named("base:gold_block");

const CX: f64 = 16.0;
const CY: f64 = 20.0;
const R: f64 = 12.0;

pub fn register(r: &mut Registry) {
    r.dimension(&DIM)
        .bare()
        .height_cubes(-1, 3)
        .sky_above(3)
        .fixed_time(6000)
        .spawn_point(|_| [4, 7, 8].into())
        .down(pull)
        .generator(room);
}

fn pull(p: Vec3) -> Option<Vec3> {
    let dx = p.x - CX;
    let dy = p.y - CY;
    if dx > 0.0 && dy < 0.0 {
        let len = (dx * dx + dy * dy).sqrt();
        if len > 1e-6 {
            return Some(Vec3::new(dx / len, dy / len, 0.0));
        }
    }
    if p.x >= CX + R { Some(Vec3::new(1.0, 0.0, 0.0)) } else { Some(Vec3::new(0.0, -1.0, 0.0)) }
}

fn ground(x: i32, y: i32) -> bool {
    if (5..=7).contains(&y) && x <= CX as i32 {
        return true;
    }
    if (28..=31).contains(&x) && (8..=40).contains(&y) {
        return true;
    }
    let dx = x as f64 + 0.5 - CX;
    let dy = y as f64 + 0.5 - CY;
    if dx >= 0.0 && dy <= 0.0 {
        let d2 = dx * dx + dy * dy;
        if d2 >= R * R && d2 <= (R + 6.0) * (R + 6.0) {
            return true;
        }
    }
    false
}

fn room(g: &mut Gen) {
    let o = g.origin();
    let stone = STONE.id();
    let gold = GOLD.id();
    for z in 0..16 {
        for y in 0..16 {
            for x in 0..16 {
                let wx = o.x + x as i32;
                let wy = o.y + y as i32;
                let wz = o.z + z as i32;
                if !(4..12).contains(&wz) || !ground(wx, wy) {
                    continue;
                }
                g.set(x as usize, y as usize, z as usize, if wx >= 24 { gold } else { stone });
            }
        }
    }
}
