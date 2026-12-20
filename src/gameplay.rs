use bevy::prelude::*;
use bevy::input::touch::Touches;
use crate::Player;

pub struct GameplayPlugin;

#[derive(Resource, Default)]
pub struct PlacedBlocks {
    pub blocks: Vec<BlockRecord>,
}

#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub struct BlockRecord {
    pub position: [i32; 3],
    pub kind: String,
}

#[derive(Component)]
pub struct PlacedBlock;

#[derive(Resource)]
pub struct BlockAssets {
    pub mesh: Handle<Mesh>,
    pub material: Handle<StandardMaterial>,
}

impl Plugin for GameplayPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<PlacedBlocks>()
            .add_systems(Startup, setup_block_assets)
            .add_systems(Update, (
                player_movement,
                place_block,
                remove_block,
                mobile_touch_controls,
            ));
    }
}

fn setup_block_assets(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    commands.insert_resource(BlockAssets {
        mesh: meshes.add(Cuboid::new(1.0, 1.0, 1.0)),
        material: materials.add(StandardMaterial {
            base_color: Color::srgb(0.42, 0.29, 0.17),
            perceptual_roughness: 1.0,
            ..default()
        }),
    });
}

fn player_movement(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    mut query: Query<&mut Transform, With<Player>>,
) {
    let Ok(mut transform) = query.get_single_mut() else { return; };
    let mut direction = Vec3::ZERO;
    let forward = *transform.forward();
    let right = *transform.right();
    if keys.pressed(KeyCode::KeyW) { direction += forward; }
    if keys.pressed(KeyCode::KeyS) { direction -= forward; }
    if keys.pressed(KeyCode::KeyD) { direction += right; }
    if keys.pressed(KeyCode::KeyA) { direction -= right; }
    if keys.pressed(KeyCode::Space) { direction.y += 1.0; }
    if keys.pressed(KeyCode::ShiftLeft) { direction.y -= 1.0; }
    if direction.length_squared() > 0.0 {
        transform.translation += direction.normalize() * 12.0 * time.delta_secs();
    }
}

fn place_block(
    mut commands: Commands,
    keys: Res<ButtonInput<KeyCode>>,
    camera: Query<&Transform, With<Player>>,
    assets: Res<BlockAssets>,
    mut world: ResMut<PlacedBlocks>,
) {
    if !keys.just_pressed(KeyCode::KeyF) { return; }
    let Ok(camera) = camera.get_single() else { return; };
    let point = camera.translation + *camera.forward() * 5.0;
    let pos = [point.x.round() as i32, point.y.round() as i32, point.z.round() as i32];
    spawn_block(&mut commands, &assets, &mut world, pos);
}

fn remove_block(
    mut commands: Commands,
    keys: Res<ButtonInput<KeyCode>>,
    camera: Query<&Transform, With<Player>>,
    query: Query<(Entity, &Transform), With<PlacedBlock>>,
    mut world: ResMut<PlacedBlocks>,
) {
    if !keys.just_pressed(KeyCode::KeyG) { return; }
    let Ok(camera) = camera.get_single() else { return; };
    remove_target(&mut commands, &query, &mut world, camera);
}

fn spawn_block(commands: &mut Commands, assets: &BlockAssets, world: &mut PlacedBlocks, pos: [i32; 3]) {
    if world.blocks.iter().any(|b| b.position == pos) { return; }
    commands.spawn((
        Mesh3d(assets.mesh.clone()),
        MeshMaterial3d(assets.material.clone()),
        Transform::from_xyz(pos[0] as f32, pos[1] as f32, pos[2] as f32),
        PlacedBlock,
    ));
    world.blocks.push(BlockRecord { position: pos, kind: "stone".into() });
}

fn remove_target(
    commands: &mut Commands,
    query: &Query<(Entity, &Transform), With<PlacedBlock>>,
    world: &mut PlacedBlocks,
    camera: &Transform,
) {
    let origin = camera.translation;
    let forward = *camera.forward();
    let target = query.iter()
        .filter_map(|(entity, transform)| {
            let delta = transform.translation - origin;
            let distance = delta.length();
            (distance < 8.0 && distance > 0.1 && delta.normalize().dot(forward) > 0.94)
                .then_some((entity, distance, transform.translation))
        })
        .min_by(|a, b| a.1.total_cmp(&b.1));
    if let Some((entity, _, p)) = target {
        let pos = [p.x.round() as i32, p.y.round() as i32, p.z.round() as i32];
        world.blocks.retain(|b| b.position != pos);
        commands.entity(entity).despawn();
    }
}

// Mobile layout: drag on the left half to move; drag on the right half to
// turn the camera. Tap the lower-right action zones to place/remove blocks.
// Coordinates are logical window pixels, so this scales with device density.
fn mobile_touch_controls(
    time: Res<Time>,
    touches: Res<Touches>,
    windows: Query<&Window, With<bevy::window::PrimaryWindow>>,
    // The player camera is never a placed block. Mark the query as disjoint
    // from `placed_query` so Bevy can safely validate both Transform accesses.
    mut player: Query<&mut Transform, (With<Player>, Without<PlacedBlock>)>,
    mut commands: Commands,
    assets: Res<BlockAssets>,
    mut world: ResMut<PlacedBlocks>,
    placed_query: Query<(Entity, &Transform), With<PlacedBlock>>,
) {
    let Ok(window) = windows.get_single() else { return; };
    let Ok(mut transform) = player.get_single_mut() else { return; };
    let width = window.width();
    let height = window.height();

    for touch in touches.iter_just_pressed() {
        let pos = touch.position();
        if pos.x < width * 0.42 {
            let center = Vec2::new(width * 0.20, height * 0.72);
            let stick = ((pos - center) / (height * 0.22)).clamp(Vec2::splat(-1.0), Vec2::splat(1.0));
            let forward = *transform.forward();
            let right = *transform.right();
            let direction = right * stick.x + forward * -stick.y;
            transform.translation += direction * 9.0 * time.delta_secs();
        } else if pos.x > width * 0.45 && pos.y > height * 0.20 {
            let delta = touch.delta();
            let yaw = -delta.x * 0.004;
            let pitch = -delta.y * 0.004;
            transform.rotate_y(yaw);
            let right = *transform.right();
            transform.rotate(Quat::from_axis_angle(right, pitch));
        }
    }

    for touch in touches.iter_just_pressed() {
        let pos = touch.position();
        if pos.x > width * 0.78 && pos.y > height * 0.72 {
            let point = transform.translation + *transform.forward() * 5.0;
            let block_pos = [point.x.round() as i32, point.y.round() as i32, point.z.round() as i32];
            spawn_block(&mut commands, &assets, &mut world, block_pos);
        } else if pos.x > width * 0.78 && pos.y < height * 0.22 {
            remove_target(&mut commands, &placed_query, &mut world, &transform);
        }
    }
}
