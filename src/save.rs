//! Saving and loading the world (player edits, position, time of day).

use std::fs;
use crate::launch::LaunchConfig;
use crate::survival::Vitals;

use bevy::prelude::*;
use bevy::window::AppLifecycle;
use serde::{Deserialize, Serialize};

use crate::blocks::{Block,BLOCK_COUNT,PAGE_COUNT};
use crate::player::{Hotbar, InitialState, Player, SpawnPoint};
use crate::sky::TimeOfDay;
use crate::world::VoxelWorld;


#[derive(Serialize, Deserialize)]
struct SaveData {
    seed: u32,
    pos: [f32; 3],
    yaw: f32,
    pitch: f32,
    slot: usize,
    time: f32,
    flying: bool,
    edits: Vec<([i32; 3], u8)>,
    #[serde(default)] page: usize,
    #[serde(default)] inventory: [u16; 21],
    #[serde(default = "full_health")] health: f32,
    #[serde(default = "full_health")] hunger: f32,
    #[serde(default)] generator: u8,
    #[serde(default)] inventory_extra: [u16;18],
}

fn full_health() -> f32 { 20.0 }

fn load(config: &LaunchConfig) -> Option<SaveData> {
    let text = fs::read_to_string(config.world_path()).ok()?;
    match ron::from_str::<SaveData>(&text) {
        Ok(d) => Some(d),
        Err(e) => {
            warn!("Unreadable save: {e}");
            let path=config.world_path();
            let backup=path.with_extension("unreadable.ron");
            if !backup.exists() { if let Err(err)=fs::copy(&path,&backup){error!("Could not preserve unreadable save: {err}");} }
            None
        }
    }
}

/// Runs before everything else: builds the world resource and the initial player state.
pub fn init_world(mut commands: Commands, config: Res<LaunchConfig>) {
    let save = load(&config);
    let seed = save.as_ref().map(|s| s.seed).unwrap_or(config.seed);
    // Old RON saves omit generator and therefore always regenerate legacy terrain.
    let generator=save.as_ref().map(|s|s.generator.min(1)).unwrap_or(config.generator);
    let mut world = VoxelWorld::new(seed,generator);
    let spawn = world.find_spawn();
    let init = if let Some(s) = save {
        for (p, b) in &s.edits {
            world.add_edit(IVec3::new(p[0], p[1], p[2]), Block::from_u8(*b));
        }
        let mut inventory=[0;BLOCK_COUNT];
        inventory[..21].copy_from_slice(&s.inventory.map(|n|n.min(999)));
        inventory[21..].copy_from_slice(&s.inventory_extra.map(|n|n.min(999)));
        InitialState {
            pos: if s.pos.iter().all(|v| v.is_finite() && v.abs() < 1_000_000.0) { Vec3::from(s.pos) } else { spawn },
            yaw: if s.yaw.is_finite() { s.yaw } else { 0.0 },
            pitch: if s.pitch.is_finite() { s.pitch.clamp(-1.54,1.54) } else { 0.0 },
            slot: s.slot,
            time: if s.time.is_finite() { s.time.rem_euclid(1.0) } else {0.2},
            flying: s.flying && !config.survival,
            page: s.page.min(PAGE_COUNT-1), inventory, health: if s.health.is_finite() { s.health.clamp(1.0,20.0) } else { 20.0 },
            hunger:if s.hunger.is_finite(){s.hunger.clamp(0.0,20.0)}else{20.0},
        }
    } else {
        InitialState {
            pos: spawn,
            yaw: 0.0,
            pitch: -0.1,
            slot: 0,
            time: 0.2,
            flying: false,
            page: 0, inventory: [0;BLOCK_COUNT], health: 20.0,hunger:20.0,
        }
    };
    // Make sure the ground under the player exists before the first physics step.
    let pc = IVec2::new((init.pos.x.floor() as i32).div_euclid(16), (init.pos.z.floor() as i32).div_euclid(16));
    for dx in -1..=1 {
        for dz in -1..=1 {
            world.ensure_chunk(pc + IVec2::new(dx, dz));
        }
    }
    commands.insert_resource(TimeOfDay(init.time));
    commands.insert_resource(SpawnPoint(spawn));
    commands.insert_resource(init);
    commands.insert_resource(world);
}

fn write_save(
    world: &VoxelWorld,
    player: &Query<(&Transform, &Player)>,
    hotbar: &Hotbar,
    tod: &TimeOfDay,
    config: &LaunchConfig,
    vitals: &Vitals,
) {
    let Ok((tf, p)) = player.get_single() else { return; };
    let feet = tf.translation - Vec3::Y * 1.62;
    let data = SaveData {
        seed: world.seed,
        pos: feet.to_array(),
        yaw: p.yaw,
        pitch: p.pitch,
        slot: hotbar.selected,
        time: tod.0,
        flying: p.flying,
        edits: world.all_edits(),
        page: hotbar.page,
        inventory: hotbar.inventory[..21].try_into().expect("legacy inventory length"),
        inventory_extra: hotbar.inventory[21..].try_into().expect("new inventory length"),
        health: vitals.health, hunger:vitals.hunger, generator:world.generator,
    };
    let path = config.world_path();
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    match ron::ser::to_string(&data) {
        Ok(text) => {
            let tmp = path.with_extension("tmp");
            if fs::write(&tmp, text).is_ok() {
                if let Err(e) = fs::rename(&tmp, &path) {
                    warn!("Could not finalize save: {e}");
                }
            }
        }
        Err(e) => warn!("Could not serialize save: {e}"),
    }
}

pub fn autosave(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    mut lifecycle: EventReader<AppLifecycle>,
    world: Res<VoxelWorld>,
    player: Query<(&Transform, &Player)>,
    hotbar: Res<Hotbar>,
    tod: Res<TimeOfDay>,
    config: Res<LaunchConfig>,
    vitals: Res<Vitals>,
    mut timer: Local<f32>,
) {
    *timer += time.delta_secs();
    let mut now = keys.just_pressed(KeyCode::F5);
    for ev in lifecycle.read() {
        if matches!(ev, AppLifecycle::WillSuspend | AppLifecycle::Suspended) {
            now = true;
        }
    }
    if now || *timer > 10.0 {
        *timer = 0.0;
        write_save(&world, &player, &hotbar, &tod, &config, &vitals);
    }
}

