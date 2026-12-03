//! An item on the east face falls toward the planet, not down in the world.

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
    t.c().teleport([130.0, 20.0, 0.5]);
    t.secs(1.0).await?;
    let mut hit = None;
    for x in (0..208).rev().step_by(16) {
        let name = t.block([x, 0, 0]).await?;
        if name != "core:air" && !name.contains("water") {
            hit = Some(x);
            break;
        }
    }
    let hit = hit.ok_or("the east face did not generate")?;
    let mut surface = hit;
    for x in (hit + 1)..(hit + 16) {
        let name = t.block([x, 0, 0]).await?;
        if name == "core:air" || name.contains("water") {
            break;
        }
        surface = x;
    }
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
