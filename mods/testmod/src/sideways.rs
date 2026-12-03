//! West of x = 8, gravity is straight down. From x = 8 it pulls east, onto the gold wall.

use weft_sdk::*;

static DIM: Dimension = Dimension::named("sideways");
static STONE: Block = Block::named("base:stone");
static GOLD: Block = Block::named("base:gold_block");

pub fn register(r: &mut Registry) {
    r.dimension(&DIM)
        .bare()
        .height_cubes(-1, 1)
        .sky_above(1)
        .fixed_time(6000)
        .spawn_point(|_| [4, 4, 8].into())
        .down(|p| if p.x >= 8.0 { Some(Vec3::new(1.0, 0.0, 0.0)) } else { Some(Vec3::new(0.0, -1.0, 0.0)) })
        .generator(room);
}

fn room(g: &mut Gen) {
    let o = g.origin();
    if o.x != 0 || o.y != 0 || o.z != 0 {
        return;
    }
    let stone = STONE.id();
    let gold = GOLD.id();
    for z in 3..13 {
        for x in 2..8 {
            g.set(x, 4, z, stone);
        }
    }
    for y in 0..16 {
        for z in 2..14 {
            g.set(9, y, z, gold);
        }
    }
}
