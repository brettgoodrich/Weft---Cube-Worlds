//! A small cube planet: six faces, a solid core, and gravity that bends around the edges.

mod gravity;
mod terrain;

/// Half-size of the cube, in blocks. Faces sit about this far from the origin.
pub const HALF: i32 = 96;

use base_api::sky_objects::{MOON, STARS, SUN};
use weft_sdk::*;

declare_mod!(deps: ["base"], init: init);

static PLANET: Dimension = Dimension::named("planet");
static TURF: Block = Block::named("turf");

fn init(r: &mut Registry) {
    r.block(&TURF)
        .texture("base:dirt")
        .top("base:grass_top")
        .tint_kind(&tints::GRASS)
        .sides("base:dirt")
        .layer("base:grass_side_overlay")
        .tint_kind(&tints::GRASS)
        .sound_group("grass")
        .hardness(0.6)
        .mined_by("shovel", tool_tier::HAND)
        .drops("base:dirt", 1)
        .prop("face", ["up", "down", "north", "south", "west", "east"])
        .states(|p, s| {
            let dir = Dir::from_name(p.get("face")).unwrap_or(Dir::Up);
            s.orientation(Orientation::up(dir))
        });
    r.dimension(&PLANET)
        .bare()
        .height_cubes(-16, 16)
        .sky_above(16)
        .spawn_point(terrain::spawn_block)
        .down(|p| gravity::pull(p.x, p.y, p.z).map(|d| Vec3::new(d[0], d[1], d[2])))
        .generator(terrain::fill);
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
