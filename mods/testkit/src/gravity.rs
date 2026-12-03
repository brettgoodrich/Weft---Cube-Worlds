//! A dimension whose pull is +X, so entities rest on a wall.

use weft_sdk::*;

pub static DIM: Dimension = Dimension::named("sideways");
pub static TILT: Dimension = Dimension::named("tilt");
pub static PULL: Dimension = Dimension::named("pull");
static STONE: Block = Block::named("base:stone");

pub fn register(r: &mut Registry) {
    r.dimension(&DIM)
        .bare()
        .no_block_updates()
        .height_cubes(-1, 1)
        .sky_above(1)
        .fixed_time(6000)
        .spawn_point(|_| [8, 4, 8].into())
        .down(|_| Some(Vec3::new(1.0, 0.0, 0.0)))
        .generator(|g| {
            let o = g.origin();
            if o.x != 0 || o.y != 0 || o.z != 0 {
                return;
            }
            let stone = STONE.id();
            for z in 4..13 {
                for x in 4..13 {
                    g.set(x, 4, z, stone);
                }
            }
        });
    r.dimension(&TILT)
        .bare()
        .no_block_updates()
        .height_cubes(-1, 1)
        .sky_above(1)
        .fixed_time(6000)
        .spawn_point(|_| [8, 4, 8].into())
        .down(|_| Some(Vec3::new(1.0, -2.0, 0.0)))
        .generator(|g| {
            let o = g.origin();
            if o.x != 0 || o.y != 0 || o.z != 0 {
                return;
            }
            let stone = STONE.id();
            for z in 4..13 {
                for x in 4..13 {
                    g.set(x, 4, z, stone);
                }
            }
        });
    r.dimension(&PULL)
        .bare()
        .height_cubes(-1, 1)
        .sky_above(1)
        .fixed_time(6000)
        .spawn_point(|_| [4, 2, 8].into())
        .down(|_| Some(Vec3::new(1.0, 0.0, 0.0)))
        .generator(|_| {});
}
