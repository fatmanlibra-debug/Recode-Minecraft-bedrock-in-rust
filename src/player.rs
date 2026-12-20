//! Player entity, input aggregation, physics and block interaction.

use bevy::input::mouse::{AccumulatedMouseMotion, MouseWheel};
use bevy::core_pipeline::tonemapping::Tonemapping;
use bevy::gizmos::config::{DefaultGizmoConfigGroup, GizmoConfigStore};
use bevy::pbr::{DistanceFog, FogFalloff};
use bevy::prelude::*;
use bevy::render::camera::Projection;

use crate::blocks::{hash2, Atlas, Block, HOTBAR};
use crate::world::{block_cube_mesh, raycast, DirtyChunks, RenderDist, VoxelWorld, HEIGHT};

const HALF_W: f32 = 0.3;
const BODY_H: f32 = 1.8;
const EYE: f32 = 1.62;
const REACH: f32 = 6.0;
pub const LOOK_SENS: f32 = 0.0045;

#[derive(Component)]
pub struct Player {
    pub vel: Vec3,
    pub on_ground: bool,
    pub flying: bool,
    pub yaw: f32,
    pub pitch: f32,
}

#[derive(Resource, Default)]
pub struct PlayerInput {
    pub move_axis: Vec2,
    pub jump: bool,
    pub descend: bool,
    pub sprint: bool,
    pub look: Vec2,
    pub toggle_fly: bool,
    pub place: bool,
    pub break_: bool,
}

#[derive(Resource, Default)]
pub struct Hotbar {
    pub selected: usize,
    pub label_timer: f32,
}

impl Hotbar {
    pub fn select(&mut self, i: usize) {
        self.selected = i.min(HOTBAR.len() - 1);
        self.label_timer = 1.6;
    }
    pub fn block(&self) -> Block {
        HOTBAR[self.selected]
    }
}

#[derive(Resource, Default)]
pub struct Selection {
    pub hit: Option<(IVec3, IVec3)>,
}

#[derive(Resource)]
pub struct SpawnPoint(pub Vec3);

/// State restored from a save file (or defaults) before the player spawns.
#[derive(Resource)]
pub struct InitialState {
    pub pos: Vec3,
    pub yaw: f32,
    pub pitch: f32,
    pub slot: usize,
    pub time: f32,
    pub flying: bool,
}

#[derive(Component)]
pub struct Particle {
    vel: Vec3,
    life: f32,
}

#[derive(Resource)]
pub struct ParticleMesh(pub Handle<Mesh>);

#[derive(Resource, Default)]
pub struct Underwater(pub bool);

/// 1.0 right after placing/breaking, decays to 0; drives the hand animation.
#[derive(Resource, Default)]
pub struct Swing(pub f32);

#[derive(Component)]
pub struct HeldBlock;

pub fn setup_gizmos(mut store: ResMut<GizmoConfigStore>) {
    let (config, _) = store.config_mut::<DefaultGizmoConfigGroup>();
    // Draw the block outline slightly in front of the terrain so it never z-fights.
    config.depth_bias = -0.02;
    config.line_width = 2.5;
}

pub fn spawn_player(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    init: Res<InitialState>,
    dist: Res<RenderDist>,
    atlas: Res<Atlas>,
    mut hotbar: ResMut<Hotbar>,
) {
    hotbar.selected = init.slot.min(HOTBAR.len() - 1);
    commands.insert_resource(ParticleMesh(meshes.add(Cuboid::new(0.12, 0.12, 0.12))));
    let end = (dist.0 * 16) as f32;
    let hand_mesh = meshes.add(block_cube_mesh(hotbar.block()));
    commands
        .spawn((
            Camera3d::default(),
            Msaa::Off,
            // All lighting is baked, so skip tone mapping for exact, Minecraft-like colours.
            Tonemapping::None,
            Projection::Perspective(PerspectiveProjection {
                fov: 72.0_f32.to_radians(),
                near: 0.05,
                far: 1000.0,
                ..default()
            }),
            DistanceFog {
                color: Color::srgb(0.47, 0.68, 0.96),
                falloff: FogFalloff::Linear {
                    start: end * 0.5,
                    end: end - 4.0,
                },
                ..default()
            },
            Transform::from_translation(init.pos + Vec3::Y * EYE),
            Player {
                vel: Vec3::ZERO,
                on_ground: false,
                flying: init.flying,
                yaw: init.yaw,
                pitch: init.pitch,
            },
        ))
        .with_children(|p| {
            p.spawn((
                Mesh3d(hand_mesh),
                MeshMaterial3d(atlas.solid.clone()),
                Transform::from_xyz(0.42, -0.38, -0.75)
                    .with_rotation(Quat::from_euler(EulerRot::YXZ, -0.55, 0.25, 0.0))
                    .with_scale(Vec3::splat(0.30)),
                HeldBlock,
            ));
        });
}

/// Keeps the held block in sync with the hotbar and animates bobbing and swinging.
pub fn animate_hand(
    time: Res<Time>,
    hotbar: Res<Hotbar>,
    mut swing: ResMut<Swing>,
    mut meshes: ResMut<Assets<Mesh>>,
    player: Query<&Player>,
    mut hand: Query<(&mut Transform, &mut Mesh3d), With<HeldBlock>>,
    mut shown: Local<usize>,
) {
    let dt = time.delta_secs();
    if swing.0 > 0.0 {
        swing.0 = (swing.0 - dt * 4.5).max(0.0);
    }
    let speed = player
        .get_single()
        .map(|p| Vec2::new(p.vel.x, p.vel.z).length())
        .unwrap_or(0.0);
    let Ok((mut tf, mut mesh)) = hand.get_single_mut() else { return; };
    if *shown != hotbar.selected + 1 {
        *shown = hotbar.selected + 1;
        mesh.0 = meshes.add(block_cube_mesh(hotbar.block()));
    }
    let t = time.elapsed_secs();
    let bob = (speed / 5.0).min(1.0);
    let s = (swing.0 * std::f32::consts::PI).sin();
    tf.translation = Vec3::new(
        0.42 - s * 0.18,
        -0.38 + (t * 9.0).sin().abs() * 0.015 * bob - s * 0.12,
        -0.75 - s * 0.22,
    );
    tf.rotation = Quat::from_euler(EulerRot::YXZ, -0.55 + s * 0.5, 0.25 - s * 0.9, 0.0);
}

pub fn reset_input(mut input: ResMut<PlayerInput>) {
    *input = PlayerInput::default();
}

const DIGITS: [KeyCode; 9] = [
    KeyCode::Digit1,
    KeyCode::Digit2,
    KeyCode::Digit3,
    KeyCode::Digit4,
    KeyCode::Digit5,
    KeyCode::Digit6,
    KeyCode::Digit7,
    KeyCode::Digit8,
    KeyCode::Digit9,
];

pub fn desktop_input(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    motion: Res<AccumulatedMouseMotion>,
    mut wheel: EventReader<MouseWheel>,
    mut input: ResMut<PlayerInput>,
    mut hotbar: ResMut<Hotbar>,
    mut cooldown: Local<f32>,
) {
    let mut m = Vec2::ZERO;
    if keys.pressed(KeyCode::KeyW) {
        m.y += 1.0;
    }
    if keys.pressed(KeyCode::KeyS) {
        m.y -= 1.0;
    }
    if keys.pressed(KeyCode::KeyD) {
        m.x += 1.0;
    }
    if keys.pressed(KeyCode::KeyA) {
        m.x -= 1.0;
    }
    if m != Vec2::ZERO {
        input.move_axis = m;
    }
    if keys.pressed(KeyCode::Space) {
        input.jump = true;
    }
    if keys.pressed(KeyCode::ShiftLeft) {
        input.descend = true;
    }
    input.sprint = keys.pressed(KeyCode::ControlLeft) || keys.pressed(KeyCode::ControlRight);
    if keys.just_pressed(KeyCode::KeyF) {
        input.toggle_fly = true;
    }
    if mouse.pressed(MouseButton::Right) {
        input.look += motion.delta;
    }
    let dt = time.delta_secs();
    let arrows = Vec2::new(
        (keys.pressed(KeyCode::ArrowRight) as i32 - keys.pressed(KeyCode::ArrowLeft) as i32) as f32,
        (keys.pressed(KeyCode::ArrowDown) as i32 - keys.pressed(KeyCode::ArrowUp) as i32) as f32,
    );
    input.look += arrows * 450.0 * dt;

    *cooldown -= dt;
    if mouse.pressed(MouseButton::Left) {
        if *cooldown <= 0.0 {
            input.break_ = true;
            *cooldown = 0.25;
        }
    } else {
        *cooldown = 0.0;
    }
    if mouse.just_pressed(MouseButton::Middle) || keys.just_pressed(KeyCode::KeyE) {
        input.place = true;
    }
    for (i, k) in DIGITS.iter().enumerate() {
        if keys.just_pressed(*k) {
            hotbar.select(i);
        }
    }
    for ev in wheel.read() {
        let dir = if ev.y > 0.0 { -1 } else { 1 };
        let n = HOTBAR.len() as i32;
        let next = (hotbar.selected as i32 + dir).rem_euclid(n);
        hotbar.select(next as usize);
    }
}

fn collides(world: &VoxelWorld, feet: Vec3) -> bool {
    let x0 = (feet.x - HALF_W).floor() as i32;
    let x1 = (feet.x + HALF_W - 0.001).floor() as i32;
    let y0 = feet.y.floor() as i32;
    let y1 = (feet.y + BODY_H - 0.001).floor() as i32;
    let z0 = (feet.z - HALF_W).floor() as i32;
    let z1 = (feet.z + HALF_W - 0.001).floor() as i32;
    for x in x0..=x1 {
        for y in y0..=y1 {
            for z in z0..=z1 {
                if world.solid_for_physics(IVec3::new(x, y, z)) {
                    return true;
                }
            }
        }
    }
    false
}

pub fn player_physics(
    time: Res<Time>,
    input: Res<PlayerInput>,
    world: Res<VoxelWorld>,
    spawn: Res<SpawnPoint>,
    mut q: Query<(&mut Transform, &mut Player)>,
) {
    let Ok((mut tf, mut p)) = q.get_single_mut() else { return; };
    let dt = time.delta_secs().min(0.05);

    p.yaw -= input.look.x * LOOK_SENS;
    p.pitch = (p.pitch - input.look.y * LOOK_SENS).clamp(-1.54, 1.54);
    tf.rotation = Quat::from_euler(EulerRot::YXZ, p.yaw, p.pitch, 0.0);

    if input.toggle_fly {
        p.flying = !p.flying;
        p.vel = Vec3::ZERO;
    }

    let mut feet = tf.translation - Vec3::Y * EYE;
    let water_cell = IVec3::new(feet.x.floor() as i32, (feet.y + 0.5).floor() as i32, feet.z.floor() as i32);
    let in_water = world.get(water_cell) == Block::Water;

    let fwd = Vec3::new(-p.yaw.sin(), 0.0, -p.yaw.cos());
    let right = Vec3::new(p.yaw.cos(), 0.0, -p.yaw.sin());
    let mut wish = right * input.move_axis.x + fwd * input.move_axis.y;
    if wish.length() > 1.0 {
        wish = wish.normalize();
    }
    let speed = if p.flying {
        11.0
    } else if in_water {
        2.8
    } else if input.sprint {
        7.2
    } else {
        4.8
    };
    let accel = if p.on_ground || p.flying || in_water { 14.0 } else { 5.0 };
    let k = 1.0 - (-accel * dt).exp();
    p.vel.x += (wish.x * speed - p.vel.x) * k;
    p.vel.z += (wish.z * speed - p.vel.z) * k;

    if p.flying {
        p.vel.y = (input.jump as i32 - input.descend as i32) as f32 * 8.0;
    } else if in_water {
        p.vel.y -= 6.0 * dt;
        if input.jump {
            p.vel.y = (p.vel.y + 22.0 * dt).min(3.5);
        }
        p.vel.y *= (1.0 - 2.0 * dt).max(0.0);
    } else {
        p.vel.y = (p.vel.y - 28.0 * dt).max(-45.0);
        if input.jump && p.on_ground {
            p.vel.y = 8.6;
        }
    }

    let was_grounded = p.on_ground;
    let mut step_up = false;

    let nx = feet + Vec3::new(p.vel.x * dt, 0.0, 0.0);
    if !collides(&world, nx) {
        feet = nx;
    } else {
        if !collides(&world, nx + Vec3::Y * 1.05) {
            step_up = true;
        }
        p.vel.x = 0.0;
    }
    let nz = feet + Vec3::new(0.0, 0.0, p.vel.z * dt);
    if !collides(&world, nz) {
        feet = nz;
    } else {
        if !collides(&world, nz + Vec3::Y * 1.05) {
            step_up = true;
        }
        p.vel.z = 0.0;
    }
    let ny = feet + Vec3::new(0.0, p.vel.y * dt, 0.0);
    if !collides(&world, ny) {
        feet = ny;
        p.on_ground = false;
    } else {
        p.on_ground = p.vel.y < 0.0;
        p.vel.y = 0.0;
    }

    // Auto-jump up single-block steps, handy on touch screens.
    if step_up && was_grounded && !p.flying && !in_water && input.move_axis.length() > 0.1 {
        p.vel.y = 8.2;
    }

    if feet.y < -30.0 {
        feet = spawn.0;
        p.vel = Vec3::ZERO;
    }
    feet.y = feet.y.min(HEIGHT as f32 + 100.0);
    tf.translation = feet + Vec3::Y * EYE;
}

pub fn update_selection(
    world: Res<VoxelWorld>,
    mut selection: ResMut<Selection>,
    q: Query<&Transform, With<Player>>,
) {
    let Ok(tf) = q.get_single() else { return; };
    selection.hit = raycast(&world, tf.translation, *tf.forward(), REACH);
}

fn overlaps_player(feet: Vec3, cell: IVec3) -> bool {
    let c = cell.as_vec3();
    feet.x + HALF_W > c.x
        && feet.x - HALF_W < c.x + 1.0
        && feet.z + HALF_W > c.z
        && feet.z - HALF_W < c.z + 1.0
        && feet.y + BODY_H > c.y
        && feet.y < c.y + 1.0
}

pub fn block_interaction(
    mut commands: Commands,
    time: Res<Time>,
    input: Res<PlayerInput>,
    hotbar: Res<Hotbar>,
    selection: Res<Selection>,
    mut world: ResMut<VoxelWorld>,
    mut dirty: ResMut<DirtyChunks>,
    particle_mesh: Res<ParticleMesh>,
    mut swing: ResMut<Swing>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    q: Query<&Transform, With<Player>>,
) {
    let Ok(tf) = q.get_single() else { return; };
    if input.break_ || input.place {
        swing.0 = 1.0;
    }
    let Some((hit, normal)) = selection.hit else { return; };
    if input.break_ {
        let b = world.get(hit);
        if b.is_breakable() {
            dirty.0.extend(world.set_block(hit, Block::Air));
            let mat = materials.add(StandardMaterial {
                base_color: b.particle_color(),
                unlit: true,
                ..default()
            });
            let center = hit.as_vec3() + Vec3::splat(0.5);
            let t = (time.elapsed_secs() * 1000.0) as i32;
            for i in 0..8 {
                let r = |s: u32| hash2(t + i, i * 7 + s as i32, s) - 0.5;
                commands.spawn((
                    Mesh3d(particle_mesh.0.clone()),
                    MeshMaterial3d(mat.clone()),
                    Transform::from_translation(center + Vec3::new(r(1), r(2), r(3)) * 0.8),
                    Particle {
                        vel: Vec3::new(r(4) * 4.0, 1.5 + r(5) * 3.0, r(6) * 4.0),
                        life: 0.7,
                    },
                ));
            }
        }
    } else if input.place {
        let target = hit + normal;
        let cur = world.get(target);
        let feet = tf.translation - Vec3::Y * EYE;
        if (cur == Block::Air || cur == Block::Water)
            && target.y >= 0
            && target.y < HEIGHT
            && !overlaps_player(feet, target)
        {
            dirty.0.extend(world.set_block(target, hotbar.block()));
        }
    }
}

pub fn update_particles(
    mut commands: Commands,
    time: Res<Time>,
    mut q: Query<(Entity, &mut Transform, &mut Particle)>,
) {
    let dt = time.delta_secs();
    for (e, mut tf, mut p) in &mut q {
        p.life -= dt;
        if p.life <= 0.0 {
            commands.entity(e).despawn();
            continue;
        }
        p.vel.y -= 18.0 * dt;
        tf.translation += p.vel * dt;
        tf.scale = Vec3::splat((p.life / 0.7).clamp(0.1, 1.0));
    }
}

pub fn draw_selection(selection: Res<Selection>, mut gizmos: Gizmos) {
    if let Some((hit, _)) = selection.hit {
        gizmos.cuboid(
            Transform::from_translation(hit.as_vec3() + Vec3::splat(0.5)).with_scale(Vec3::splat(1.003)),
            Color::srgba(0.0, 0.0, 0.0, 0.9),
        );
    }
}
