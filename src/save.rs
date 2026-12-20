//! Saving and loading the world (player edits, position, time of day).

use std::fs;
use std::path::PathBuf;

use bevy::prelude::*;
use bevy::window::AppLifecycle;
use serde::{Deserialize, Serialize};

use crate::blocks::Block;
use crate::player::{Hotbar, InitialState, Player, SpawnPoint};
use crate::sky::TimeOfDay;
use crate::world::VoxelWorld;

const WORLD_SEED: u32 = 20260;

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
}

fn save_path() -> PathBuf {
    #[cfg(target_os = "android")]
    let dir = bevy::winit::ANDROID_APP
        .get()
        .and_then(|app| app.internal_data_path())
        .unwrap_or_else(|| PathBuf::from("."));
    #[cfg(not(target_os = "android"))]
    let dir = directories::ProjectDirs::from("com", "RustVoxel", "Sandbox")
        .map(|p| p.data_local_dir().to_path_buf())
        .unwrap_or_else(|| PathBuf::from("."));
    dir.join("world.ron")
}

fn load() -> Option<SaveData> {
    let text = fs::read_to_string(save_path()).ok()?;
    match ron::from_str::<SaveData>(&text) {
        Ok(d) => Some(d),
        Err(e) => {
            warn!("Ignoring unreadable save: {e}");
            None
        }
    }
}

/// Runs before everything else: builds the world resource and the initial player state.
pub fn init_world(mut commands: Commands) {
    let save = load();
    let seed = save.as_ref().map(|s| s.seed).unwrap_or(WORLD_SEED);
    let mut world = VoxelWorld::new(seed);
    let spawn = world.find_spawn();
    let init = if let Some(s) = save {
        for (p, b) in &s.edits {
            world.add_edit(IVec3::new(p[0], p[1], p[2]), Block::from_u8(*b));
        }
        InitialState {
            pos: Vec3::from(s.pos),
            yaw: s.yaw,
            pitch: s.pitch,
            slot: s.slot,
            time: s.time,
            flying: s.flying,
        }
    } else {
        InitialState {
            pos: spawn,
            yaw: 0.0,
            pitch: -0.1,
            slot: 0,
            time: 0.2,
            flying: false,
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
    };
    let path = save_path();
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
    mut timer: Local<f32>,
) {
    *timer += time.delta_secs();
    let mut now = keys.just_pressed(KeyCode::F5);
    for ev in lifecycle.read() {
        if matches!(ev, AppLifecycle::WillSuspend | AppLifecycle::Suspended) {
            now = true;
        }
    }
    if now || *timer > 20.0 {
        *timer = 0.0;
        write_save(&world, &player, &hotbar, &tod);
    }
}
