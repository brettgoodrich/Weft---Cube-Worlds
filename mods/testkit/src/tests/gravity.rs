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

/// The player falls onto that wall and walks along it.
pub async fn sideways_player(t: T) -> R {
    t.world(1).await?;
    let dim = Dimension::lookup("testkit:sideways").ok_or("no testkit:sideways")?;
    t.cmd("/dim testkit:sideways").await?;
    t.until("in sideways", Duration::from_secs(20), |t| t.state().dim == dim)
        .await?;
    t.loaded().await?;
    t.fill([12, 2, 2], [12, 14, 14], "base:stone").await?;
    t.c().teleport([6.5, 8.0, 8.5]);
    t.c().set_velocity([0.0, 0.0, 0.0]);
    t.until("against the wall", Duration::from_secs(8), |t| t.flag(client::client_flags::ON_GROUND) && t.state().pos.x > 10.5)
        .await?;
    let landed = t.state().pos;
    t.check((landed.y - 8.0).abs() < 1.0, format!("fell east, not down: {landed:?}"));
    t.c().set_look(0.0, 0.0);
    t.hold("core:forward", 1.0);
    t.secs(0.4).await?;
    let walked = t.state().pos;
    t.check((walked.x - landed.x).abs() < 1.0 && landed.y - walked.y > 2.0, format!("walks along the wall: {landed:?} -> {walked:?}"));
    Ok(())
}

/// A constant diagonal pull moves an item both east and down, more down than east.
pub async fn tilted_gravity(t: T) -> R {
    t.world(1).await?;
    let dim = Dimension::lookup("testkit:tilt").ok_or("no testkit:tilt")?;
    t.cmd("/dim testkit:tilt").await?;
    t.until("in tilt", Duration::from_secs(20), |t| t.state().dim == dim)
        .await?;
    t.loaded().await?;
    let id = t.op("spawn core:item 8 14 8").await?;
    t.secs(0.6).await?;
    let line = t.op(&format!("entity {id}")).await?;
    let v: Vec<f64> = line
        .split_whitespace()
        .skip(1)
        .take(3)
        .filter_map(|s| s.parse().ok())
        .collect();
    let [x, y, _]: [f64; 3] = v.try_into().map_err(|_| format!("item at {line}"))?;
    let (dx, dy) = (x - 8.5, y - 14.0);
    t.check(dx > 0.4 && dy < -0.8 && dx < -dy, format!("diagonal fall: dx {dx:.2} dy {dy:.2}"));
    Ok(())
}
