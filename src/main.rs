mod blocks;
mod launch;
mod marine;
mod survival;
mod hud;
mod mods;
mod player;
mod save;
mod sky;
mod touch;
mod world;

use bevy::prelude::*;
use bevy::window::{PresentMode, WindowResolution};
use mods::{ModRegistry, ModsPlugin};

#[cfg_attr(target_os = "android", bevy_main)]
fn main() {
    let config = launch::LaunchConfig::read();
    let dist = match config.graphics { 0 => 3, 1 => 2, _ => world::START_RENDER_DIST };
    App::new()
        .add_plugins(
            DefaultPlugins
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        title: "Voxelwild".into(),
                        resolution: WindowResolution::new(1280.0, 720.0),
                        present_mode: PresentMode::AutoVsync,
                        ..default()
                    }),
                    ..default()
                })
                .set(ImagePlugin::default_nearest()),
        )
        .init_resource::<ModRegistry>()
        .add_plugins(ModsPlugin)
        .init_resource::<player::PlayerInput>()
        .insert_resource(player::Hotbar { survival: config.survival, recipes: crate::survival::recipes(&config), ..default() })
        .insert_resource(config)
        .init_resource::<survival::Vitals>()
        .init_resource::<marine::MarineClock>()
        .init_resource::<marine::Fishing>()
        .init_resource::<player::Selection>()
        .init_resource::<world::DirtyChunks>()
        .init_resource::<world::LoadedChunks>()
        .init_resource::<world::Streaming>()
        .init_resource::<player::Swing>()
        .init_resource::<player::Underwater>()
        .insert_resource(world::RenderDist(dist))
        .init_resource::<touch::TouchState>()
        .init_resource::<touch::StickVis>()
        .insert_resource(ClearColor(Color::srgb(0.47, 0.68, 0.96)))
        .add_systems(PreStartup, (blocks::setup_atlas, save::init_world))
        .add_systems(
            Startup,
            (player::spawn_player, sky::setup_sky, hud::spawn_hud, player::setup_gizmos, survival::setup, marine::setup),
        )
        .add_systems(
            Update,
            (
                player::reset_input,
                player::desktop_input,
                touch::touch_input,
                player::player_physics,
                player::update_selection,
                marine::tick,
                survival::tick,
                player::block_interaction,
                world::stream_chunks,
            )
                .chain(),
        )
        .add_systems(
            Update,
            (
                player::update_particles,
                player::animate_hand,
                marine::update_models,
                world::adapt_render_distance.run_if(|c: Res<launch::LaunchConfig>| c.graphics == 2),
                player::draw_selection.run_if(|c: Res<launch::LaunchConfig>| c.graphics != 0),
                sky::update_sky,
                hud::update_hud,
                save::autosave,
            ),
        )
        .run();
}

