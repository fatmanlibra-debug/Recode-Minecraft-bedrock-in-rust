use bevy::prelude::*;
use std::{fs, path::PathBuf};
use directories::ProjectDirs;
use crate::gameplay::{BlockAssets, BlockRecord, PlacedBlock, PlacedBlocks};

pub struct PersistencePlugin;

impl Plugin for PersistencePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, save_load_controls);
    }
}

fn save_path() -> PathBuf {
    if let Some(project) = ProjectDirs::from("com", "RustVoxel", "Sandbox") {
        project.data_local_dir().join("world.ron")
    } else {
        PathBuf::from("world.ron")
    }
}

fn save_load_controls(
    keys: Res<ButtonInput<KeyCode>>,
    mut commands: Commands,
    placed_entities: Query<Entity, With<PlacedBlock>>,
    assets: Option<Res<BlockAssets>>,
    mut blocks_mut: ResMut<PlacedBlocks>,
) {
    let path = save_path();
    if keys.just_pressed(KeyCode::F5) {
        if let Some(parent) = path.parent() {
            if let Err(e) = fs::create_dir_all(parent) {
                error!("Could not create save directory: {e}");
                return;
            }
        }
        match ron::ser::to_string_pretty(&blocks_mut.blocks, ron::ser::PrettyConfig::default()) {
            Ok(data) => match fs::write(&path, data) {
                Ok(()) => info!("World saved to {}", path.display()),
                Err(e) => error!("Could not save world: {e}"),
            },
            Err(e) => error!("Could not serialize world: {e}"),
        }
    }

    if keys.just_pressed(KeyCode::F9) {
        let Some(assets) = assets else {
            warn!("Block assets are not ready yet.");
            return;
        };
        match fs::read_to_string(&path) {
            Ok(data) => match ron::from_str::<Vec<BlockRecord>>(&data) {
                Ok(loaded) => {
                    for entity in &placed_entities {
                        commands.entity(entity).despawn();
                    }
                    blocks_mut.blocks.clear();
                    for block in loaded {
                        let p = block.position;
                        commands.spawn((
                            Mesh3d(assets.mesh.clone()),
                            MeshMaterial3d(assets.material.clone()),
                            Transform::from_xyz(p[0] as f32, p[1] as f32, p[2] as f32),
                            PlacedBlock,
                        ));
                        blocks_mut.blocks.push(block);
                    }
                    info!("Loaded {} placed blocks.", blocks_mut.blocks.len());
                }
                Err(e) => error!("Could not parse save: {e}"),
            },
            Err(e) => warn!("No save found at {}: {e}", path.display()),
        }
    }
}
