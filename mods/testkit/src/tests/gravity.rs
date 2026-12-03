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

async fn in_pull(t: &T) -> R {
    t.world(5).await?;
    let dim = Dimension::lookup("testkit:pull").ok_or("no testkit:pull")?;
    t.cmd("/dim testkit:pull").await?;
    t.until("in pull", Duration::from_secs(20), |t| t.state().dim == dim)
        .await?;
    t.loaded().await?;
    t.cmd("/rule core:mob_spawning 0").await?;
    Ok(())
}

async fn sky(t: &T, at: [i32; 3]) -> Result<u32, String> {
    let v: u32 = t
        .op(&format!("light {} {} {}", at[0], at[1], at[2]))
        .await?
        .trim()
        .parse()
        .map_err(|e| format!("light: {e}"))?;
    Ok(v & 255)
}

/// A roof blocks world-up skylight. The open west side, which is up under +X gravity, still lights the room.
pub async fn sideways_skylight(t: T) -> R {
    in_pull(&t).await?;
    t.fill([0, 15, 0], [15, 15, 15], "base:stone").await?;
    t.secs(0.4).await?;
    let open = sky(&t, [4, 2, 8]).await?;
    t.check(open == 15, format!("skylight reaches under the roof from the west: {open}"));
    t.fill([0, 0, 0], [0, 14, 15], "base:stone").await?;
    t.secs(0.4).await?;
    let shut = sky(&t, [4, 2, 8]).await?;
    t.check(shut < 8, format!("sealing the west face puts the room in shade: {shut}"));
    Ok(())
}

/// Water falls toward +X, not toward world down, and stays off the block under it.
pub async fn sideways_water(t: T) -> R {
    in_pull(&t).await?;
    t.set([6, 3, 8], "base:stone").await?;
    t.set([6, 4, 8], "base:water").await?;
    t.secs(1.5).await?;
    let under = t.block([6, 3, 8]).await?;
    let east = t.block([7, 4, 8]).await?;
    t.check(under.starts_with("base:stone"), format!("water did not fall through the floor in world down: {under}"));
    t.check(east.contains("water"), format!("water flowed east: {east}"));
    Ok(())
}

/// Sand with air to the east falls that way. Sand with stone to the east stays, even when world-down is air.
pub async fn sideways_sand(t: T) -> R {
    in_pull(&t).await?;
    t.set([8, 3, 4], "base:stone").await?;
    t.fill([12, 2, 3], [12, 6, 5], "base:stone").await?;
    t.set([8, 4, 4], "base:sand").await?;
    t.set([9, 4, 10], "base:stone").await?;
    t.set([8, 4, 10], "base:sand").await?;
    t.secs(2.0).await?;
    let left = t.block([8, 4, 4]).await?;
    let held = t.block([8, 4, 10]).await?;
    let mut landed = false;
    for x in 9..12 {
        if t.block([x, 4, 4]).await?.contains("sand") {
            landed = true;
        }
    }
    t.check(!left.contains("sand"), format!("sand left its block: {left}"));
    t.check(landed, "sand came to rest against the east wall");
    t.check(held.contains("sand"), format!("sand supported to the east stays: {held}"));
    Ok(())
}
