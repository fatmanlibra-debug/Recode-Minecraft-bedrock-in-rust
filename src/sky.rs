//! Day/night cycle, sun and moon, fog, clouds and underwater tint.

use std::f32::consts::TAU;

use bevy::pbr::{DistanceFog, FogFalloff};
use bevy::prelude::*;

use crate::blocks::{hash2, Block};
use crate::player::Player;
use crate::world::{VoxelWorld, RENDER_DIST};

pub const DAY_LENGTH: f32 = 600.0;

#[derive(Resource)]
pub struct TimeOfDay(pub f32);

#[derive(Component)]
pub struct SunLight;

#[derive(Component, Clone, Copy, PartialEq)]
pub enum SkyBody {
    Sun,
    Moon,
}

#[derive(Component)]
pub struct Cloud {
    speed: f32,
}

#[derive(Resource)]
pub struct CloudMat(Handle<StandardMaterial>);

fn smooth(e0: f32, e1: f32, x: f32) -> f32 {
    let t = ((x - e0) / (e1 - e0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

pub fn setup_sky(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    commands.spawn((
        DirectionalLight {
            illuminance: 10_000.0,
            shadows_enabled: false,
            ..default()
        },
        Transform::default().looking_to(Vec3::NEG_Y, Vec3::Z),
        SunLight,
    ));

    let quad = meshes.add(Cuboid::new(40.0, 40.0, 1.0));
    let sun_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(1.0, 0.95, 0.6),
        unlit: true,
        fog_enabled: false,
        ..default()
    });
    let moon_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.85, 0.88, 0.95),
        unlit: true,
        fog_enabled: false,
        ..default()
    });
    commands.spawn((Mesh3d(quad.clone()), MeshMaterial3d(sun_mat), Transform::default(), SkyBody::Sun));
    commands.spawn((Mesh3d(quad), MeshMaterial3d(moon_mat), Transform::default(), SkyBody::Moon));

    let cloud_mat = materials.add(StandardMaterial {
        base_color: Color::srgba(1.0, 1.0, 1.0, 0.85),
        unlit: true,
        fog_enabled: false,
        alpha_mode: AlphaMode::Blend,
        ..default()
    });
    for i in 0..40 {
        let x = (hash2(i, 1, 7) - 0.5) * 400.0;
        let z = (hash2(i, 2, 7) - 0.5) * 400.0;
        let sx = 10.0 + hash2(i, 3, 7) * 18.0;
        let sz = 8.0 + hash2(i, 4, 7) * 12.0;
        commands.spawn((
            Mesh3d(meshes.add(Cuboid::new(sx, 2.0, sz))),
            MeshMaterial3d(cloud_mat.clone()),
            Transform::from_xyz(x, 58.0, z),
            Cloud { speed: 1.2 + hash2(i, 5, 7) },
        ));
    }
    commands.insert_resource(CloudMat(cloud_mat));
}

pub fn update_sky(
    time: Res<Time>,
    mut tod: ResMut<TimeOfDay>,
    world: Res<VoxelWorld>,
    cloud_mat: Res<CloudMat>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut clear: ResMut<ClearColor>,
    mut ambient: ResMut<AmbientLight>,
    mut fog: Query<&mut DistanceFog>,
    player: Query<&Transform, With<Player>>,
    mut sun: Query<(&mut Transform, &mut DirectionalLight), (With<SunLight>, Without<Player>)>,
    mut bodies: Query<
        (&mut Transform, &mut Visibility, &SkyBody),
        (Without<Player>, Without<SunLight>),
    >,
    mut clouds: Query<
        (&mut Transform, &Cloud),
        (Without<Player>, Without<SunLight>, Without<SkyBody>),
    >,
) {
    let dt = time.delta_secs();
    tod.0 = (tod.0 + dt / DAY_LENGTH).fract();
    let Ok(pt) = player.get_single() else { return; };

    let a = tod.0 * TAU;
    let elev = a.sin();
    let sun_dir = Vec3::new(a.cos() * 0.85, elev, 0.35).normalize();
    let day = smooth(-0.08, 0.22, elev);
    let dusk = (1.0 - elev.abs() / 0.28).clamp(0.0, 1.0);

    let day_col = Vec3::new(0.47, 0.68, 0.96);
    let night_col = Vec3::new(0.015, 0.02, 0.06);
    let dusk_col = Vec3::new(0.95, 0.52, 0.30);
    let mut sky = night_col.lerp(day_col, day);
    sky = sky.lerp(dusk_col, dusk * 0.6);

    // Underwater: short, blue fog.
    let head = IVec3::new(
        pt.translation.x.floor() as i32,
        pt.translation.y.floor() as i32,
        pt.translation.z.floor() as i32,
    );
    let underwater = world.get(head) == Block::Water;
    let end = (RENDER_DIST * 16) as f32;
    let (fog_col, start, far) = if underwater {
        (Vec3::new(0.08, 0.22, 0.45) * (0.3 + 0.7 * day), 0.5, 20.0)
    } else {
        (sky, end * 0.55, end - 4.0)
    };
    let fog_color = Color::srgb(fog_col.x, fog_col.y, fog_col.z);
    clear.0 = fog_color;
    for mut f in &mut fog {
        f.color = fog_color;
        f.falloff = FogFalloff::Linear { start, end: far };
    }

    let light_dir = if elev >= 0.0 { sun_dir } else { -sun_dir };
    for (mut tf, mut light) in &mut sun {
        *tf = Transform::default().looking_to(-light_dir, Vec3::Y);
        light.illuminance = 700.0 + 9_800.0 * day;
        let warm = Vec3::new(1.0, 0.96, 0.88);
        let cool = Vec3::new(0.6, 0.7, 1.0);
        let c = cool.lerp(warm, day);
        light.color = Color::srgb(c.x, c.y, c.z);
    }
    let amb = Vec3::new(0.35, 0.4, 0.55).lerp(Vec3::new(0.95, 0.97, 1.0), day);
    ambient.color = Color::srgb(amb.x, amb.y, amb.z);
    ambient.brightness = 40.0 + 380.0 * day;

    for (mut tf, mut vis, body) in &mut bodies {
        let dir = if *body == SkyBody::Sun { sun_dir } else { -sun_dir };
        tf.translation = pt.translation + dir * 450.0;
        tf.look_at(pt.translation, Vec3::Y);
        let up = if *body == SkyBody::Sun { elev > -0.15 } else { elev < 0.15 };
        *vis = if up { Visibility::Inherited } else { Visibility::Hidden };
    }

    if let Some(m) = materials.get_mut(&cloud_mat.0) {
        let b = 0.25 + 0.75 * day;
        m.base_color = Color::srgba(b, b, b + 0.03, 0.85);
    }
    for (mut tf, cloud) in &mut clouds {
        tf.translation.x += cloud.speed * dt;
        let dx = tf.translation.x - pt.translation.x;
        let dz = tf.translation.z - pt.translation.z;
        if dx > 200.0 {
            tf.translation.x -= 400.0;
        } else if dx < -200.0 {
            tf.translation.x += 400.0;
        }
        if dz > 200.0 {
            tf.translation.z -= 400.0;
        } else if dz < -200.0 {
            tf.translation.z += 400.0;
        }
    }
}
