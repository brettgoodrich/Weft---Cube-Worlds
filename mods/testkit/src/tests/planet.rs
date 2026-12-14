//! The east face is real overworld ground, and an item there falls inward.

use std::time::Duration;

use weft_sdk::*;

use crate::runner::{R, T};

pub async fn cube_planet(t: T) -> R {
    t.world(3).await?;
    let dim = Dimension::lookup("cubeworlds:planet").ok_or("no cubeworlds:planet")?;
    t.cmd("/dim cubeworlds:planet").await?;
    t.until("on the planet", Duration::from_secs(30), |t| t.state().dim == dim)
        .await?;
    t.loaded().await?;
    t.c().teleport([640.0, 20.0, 0.5]);
    t.secs(1.0).await?;
    t.loaded().await?;
    let surface = outermost_solid(&t, 0).await?;
    let name = t.block([surface, 0, 0]).await?;
    t.check(!name.contains("turf"), format!("the side face still uses turf: {name}"));
    t.check(name.contains(':'), format!("no surface block at the east face: {name}"));
    let higher = outermost_solid(&t, 80).await?;
    t.check((surface - higher).abs() <= 24, format!("east face jumped from x {surface} to {higher} over 80 blocks"));
    let at = surface + 6;
    t.c().teleport([f64::from(at) + 0.5, 30.0, 0.5]);
    let id = t.op(&format!("spawn core:item {at} 0 0")).await?;
    t.secs(1.2).await?;
    let line = t.op(&format!("entity {id}")).await?;
    let v: Vec<f64> = line
        .split_whitespace()
        .skip(1)
        .take(3)
        .filter_map(|s| s.parse().ok())
        .collect();
    let [x, y, _]: [f64; 3] = v.try_into().map_err(|_| format!("item at {line}"))?;
    t.check(x < f64::from(at) - 0.5, format!("item fell inward from {at}: {line}"));
    t.check(y.abs() < 4.0, format!("item stayed on the east face: {line}"));
    Ok(())
}

async fn outermost_solid(t: &T, y: i32) -> Result<i32, String> {
    let mut hit = None;
    for x in (400..1100).rev().step_by(8) {
        let name = t.block([x, y, 0]).await?;
        if name != "core:air" && !name.contains("water") {
            hit = Some(x);
            break;
        }
    }
    let mut surface = hit.ok_or(format!("the east face did not generate at y {y}"))?;
    for x in (surface + 1)..(surface + 24) {
        let name = t.block([x, y, 0]).await?;
        if name == "core:air" || name.contains("water") {
            break;
        }
        surface = x;
    }
    Ok(surface)
}
