//! A small cube planet: six faces, a solid core, and gravity that bends around the edges.

mod gravity;
mod terrain;

/// Half-size of the cube, in blocks. Faces sit about this far from the origin.
pub const HALF: i32 = 96;

use weft_sdk::*;

declare_mod!(deps: ["base"], init: init);

static PLANET: Dimension = Dimension::named("planet");

fn init(r: &mut Registry) {
    r.dimension(&PLANET)
        .bare()
        .height_cubes(-16, 16)
        .sky_above(16)
        .fixed_time(6000)
        .spawn_point(terrain::spawn_block)
        .down(|p| gravity::pull(p.x, p.y, p.z).map(|d| Vec3::new(d[0], d[1], d[2])))
        .generator(terrain::fill);
}
