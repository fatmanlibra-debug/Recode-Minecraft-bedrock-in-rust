mod pelt;
mod blocks;
mod texture_art;
mod launch;
mod marine;
mod homestead;
mod wildlife;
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
use bevy::pbr::PbrPlugin;
use bevy::render::RenderPlugin;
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
                        present_mode: PresentMode::Fifo,
                        ..default()
                    }),
                    ..default()
                })
                .set(ImagePlugin::default_nearest())
                .set(PbrPlugin {
                    // Mobile Vulkan drivers have exhibited intermittent GPU instance-buffer faults.
                    // All scene meshes use CPU preparation on Android; no GPU-driven indirect geometry.
                    use_gpu_instance_buffer_builder: !cfg!(target_os = "android"),
                    prepass_enabled: false,
                    add_default_deferred_lighting_plugin: false,
                })
                .set(RenderPlugin {
                    synchronous_pipeline_compilation: cfg!(target_os = "android"),
                    ..default()
                }),
        )
        .init_resource::<ModRegistry>()
        .add_plugins(ModsPlugin)
        .init_resource::<player::PlayerInput>()
        .insert_resource(player::Hotbar { survival: config.survival, recipes: crate::survival::recipes(&config), ..default() })
        .insert_resource(config)
        .init_resource::<survival::Vitals>()
        .init_resource::<marine::MarineClock>()
        .init_resource::<marine::Fishing>()
        .init_resource::<wildlife::WildlifeClock>()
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
            (player::spawn_player, sky::setup_sky, hud::spawn_hud, player::setup_gizmos, survival::setup, marine::setup,wildlife::setup),
        )
        .add_systems(
            Update,
            (
                player::reset_input,
                player::desktop_input,
                touch::touch_input,
                player::player_physics,
                player::update_selection,
                homestead::interact,
                marine::tick,
                survival::tick,
                wildlife::tick,
                player::block_interaction,
                homestead::growth,
                world::tick_fluid,
                world::stream_chunks,
                sky::update_sky,
                hud::update_hud,
                hud::update_item_images,
            )
                .chain(),
        )
        .add_systems(
            Update,
            (
                player::update_particles,
                marine::update_models,
                world::adapt_render_distance.run_if(|c: Res<launch::LaunchConfig>| c.graphics == 2),
                player::draw_selection.run_if(|c: Res<launch::LaunchConfig>| c.graphics != 0),
                save::autosave,
            ),
        )
        .run();
}

