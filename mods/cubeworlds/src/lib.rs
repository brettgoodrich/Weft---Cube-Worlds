//! A cube planet: the overworld's terrain on all six faces, and gravity that bends over the edges.

mod gravity;
mod terrain;

pub use gravity::HALF;

use base_api::dimensions::OVERWORLD;
use base_api::sky_objects::{MOON, STARS, SUN};
use weft_sdk::*;

declare_mod!(deps: ["base"], init: init);

static PLANET: Dimension = Dimension::named("planet");

fn init(r: &mut Registry) {
    // The build covers the cube, the terrain standing on it, and a margin of sky. Past that the
    // pull fades. Cubes are 16 blocks.
    let cubes = (gravity::fade_end() as i32) / 16 + 1;
    r.dimension(&PLANET)
        .height_cubes(-cubes, cubes)
        .cube(HALF)
        .terrain_of(&OVERWORLD)
        .down(|p| gravity::pull(p.x, p.y, p.z).map(|d| Vec3::new(d[0], d[1], d[2])))
        .generator(terrain::core);
    r.sky_stars(&PLANET, &STARS).count(1500);
    r.sky_body(&PLANET, &SUN)
        .texture("base:sun")
        .blend_add()
        .size(33.0)
        .glow(0xFFE633);
    r.sky_body(&PLANET, &MOON)
        .texture("base:moon_phases")
        .blend_add()
        .frames(4, 2)
        .size(23.0)
        .phase(0.5);
}
