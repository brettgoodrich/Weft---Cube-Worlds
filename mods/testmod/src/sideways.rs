//! A room where dropped mobs fall east, into a gold wall. The player still falls straight down.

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
        .spawn_point(|_| [8, 4, 8].into())
        .down(|_| Some(Vec3::new(1.0, 0.0, 0.0)))
        .generator(room);
}

fn room(g: &mut Gen) {
    let o = g.origin();
    if o.x != 0 || o.y != 0 || o.z != 0 {
        return;
    }
    let stone = STONE.id();
    let gold = GOLD.id();
    for z in 6..11 {
        for x in 6..11 {
            g.set(x, 4, z, stone);
        }
    }
    for y in 5..12 {
        for z in 5..12 {
            g.set(12, y, z, gold);
        }
    }
}
