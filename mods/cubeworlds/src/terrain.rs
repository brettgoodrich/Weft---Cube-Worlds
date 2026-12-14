//! The only part of the planet the overworld terrain does not make: a 4×4×4 core of obsidian
//! centered on the origin. Weft has no bedrock block; obsidian is the hardest one it has.

use base_api::blocks::OBSIDIAN;
use weft_sdk::*;

pub fn core(g: &mut Gen) {
    let o = g.origin();
    if o.x > 1 || o.y > 1 || o.z > 1 || o.x < -2 || o.y < -2 || o.z < -2 {
        return;
    }
    let id = OBSIDIAN.id();
    for z in 0..16 {
        for y in 0..16 {
            for x in 0..16 {
                let (wx, wy, wz) = (o.x + x as i32, o.y + y as i32, o.z + z as i32);
                if (-2..2).contains(&wx) && (-2..2).contains(&wy) && (-2..2).contains(&wz) {
                    g.set(x, y, z, id);
                }
            }
        }
    }
}
