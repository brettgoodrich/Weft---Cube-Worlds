//! Entities rest against a wall when the dimension pulls sideways.

use std::time::Duration;

use weft_sdk::*;

use crate::runner::{R, T};

async fn settle(t: &T, kind: &str, at: [i32; 3]) -> Result<[f64; 3], String> {
    let id = t
        .op(&format!("spawn {kind} {} {} {}", at[0], at[1], at[2]))
        .await?;
    t.secs(2.0).await?;
    let line = t.op(&format!("entity {id}")).await?;
    let v: Vec<f64> = line
        .split_whitespace()
        .skip(1)
        .take(3)
        .filter_map(|s| s.parse().ok())
        .collect();
    v.try_into().map_err(|_| format!("{kind} at {line}"))
}

pub async fn sideways_gravity(t: T) -> R {
    t.world(1).await?;
    let dim = Dimension::lookup("testkit:sideways").ok_or("no testkit:sideways")?;
    t.cmd("/dim testkit:sideways").await?;
    t.until("in sideways", Duration::from_secs(20), |t| t.state().dim == dim)
        .await?;
    t.loaded().await?;
    t.cmd("/rule core:mob_spawning 0").await?;
    t.fill([12, 6, 4], [12, 14, 12], "base:stone").await?;
    let item = settle(&t, "core:item", [6, 8, 5]).await?;
    let pig = settle(&t, "base:pig", [6, 8, 11]).await?;
    let on_wall = |p: [f64; 3]| p[0] > 10.5 && p[0] < 12.05;
    t.check(on_wall(item) && (item[1] - 8.0).abs() < 0.5, format!("item rests on the east wall, not the floor: {item:?}"));
    t.check(on_wall(pig) && pig[1] > 6.0, format!("pig rests on the east wall: {pig:?}"));
    Ok(())
}
