mod mods;
mod world;
mod gameplay;
mod persistence;

use bevy::prelude::*;
use bevy::window::{PresentMode, WindowResolution};
use mods::{ModRegistry, ModsPlugin};
use world::{ChunkPlugin, WorldConfig};
use gameplay::GameplayPlugin;
use persistence::PersistencePlugin;

#[cfg_attr(target_os = "android", bevy_main)]
fn main() {
    App::new()
        .insert_resource(ClearColor(Color::srgb(0.48, 0.70, 0.92)))
        .insert_resource(WorldConfig::default())
        .insert_resource(AmbientLight {
            color: Color::WHITE,
            brightness: 500.0,
        })
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Rust Voxel Sandbox".into(),
                resolution: WindowResolution::new(1280.0, 720.0),
                present_mode: PresentMode::AutoVsync,
                ..default()
            }),
            ..default()
        }))
        .init_resource::<ModRegistry>()
        .add_plugins((ChunkPlugin, ModsPlugin, GameplayPlugin, PersistencePlugin))
        .add_systems(Startup, setup_scene)
        .run();
}

#[derive(Component)]
pub struct Player;

fn setup_scene(mut commands: Commands) {
    commands.spawn((
        Camera3d::default(),
        Msaa::Off,
        Transform::from_xyz(24.0, 27.0, 34.0)
            .looking_at(Vec3::new(24.0, 0.0, 24.0), Vec3::Y),
        Player,
    ));

    commands.spawn((
        DirectionalLight {
            illuminance: 13_000.0,
            shadows_enabled: true,
            ..default()
        },
        Transform::from_rotation(Quat::from_euler(EulerRot::XYZ, -0.9, -0.7, 0.0)),
    ));

    commands.spawn((
        Text::new("RUST VOXEL SANDBOX | Desktop: WASD + Space/Shift | F place | G break | F5 save | F9 load\nTouch: left side move | drag right side look | bottom-right place | top-right break"),
        TextFont { font_size: 16.0, ..default() },
        TextColor(Color::WHITE),
        Node {
            position_type: PositionType::Absolute,
            top: Val::Px(12.0),
            left: Val::Px(12.0),
            ..default()
        },
    ));
}
