use bevy::asset::RenderAssetUsages;
use bevy::render::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;
use noise::{NoiseFn, OpenSimplex};

pub const CHUNK_SIZE: usize = 16;
pub const CHUNK_HEIGHT: usize = 32;

#[derive(Resource, Clone)]
pub struct WorldConfig {
    pub render_distance: i32,
    pub seed: u32,
}
impl Default for WorldConfig {
    fn default() -> Self { Self { render_distance: 2, seed: 42 } }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Block { Air, Grass, Dirt, Stone }

impl Block {
    fn color(self) -> [f32; 4] {
        match self {
            Block::Grass => [0.25, 0.58, 0.22, 1.0],
            Block::Dirt => [0.42, 0.27, 0.15, 1.0],
            Block::Stone => [0.43, 0.45, 0.47, 1.0],
            Block::Air => [0.0, 0.0, 0.0, 0.0],
        }
    }
}

pub fn spawn_initial_chunks(
    mut commands: Commands,
    config: Res<WorldConfig>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let noise = OpenSimplex::new(config.seed);
    let material = materials.add(StandardMaterial {
        base_color: Color::WHITE,
        perceptual_roughness: 1.0,
        ..default()
    });

    for cx in -config.render_distance..=config.render_distance {
        for cz in -config.render_distance..=config.render_distance {
            let mesh = build_voxel_chunk(cx, cz, &noise);
            commands.spawn((
                Mesh3d(meshes.add(mesh)),
                MeshMaterial3d(material.clone()),
                Transform::from_xyz((cx * CHUNK_SIZE as i32) as f32, 0.0, (cz * CHUNK_SIZE as i32) as f32),
                Name::new(format!("Voxel Chunk {cx},{cz}")),
            ));
        }
    }
}

fn terrain_height(noise: &OpenSimplex, x: i32, z: i32) -> usize {
    let broad = noise.get([x as f64 * 0.035, z as f64 * 0.035]);
    let detail = noise.get([x as f64 * 0.11 + 17.0, z as f64 * 0.11 - 9.0]);
    (9.0 + broad * 6.0 + detail * 2.0).round().clamp(3.0, (CHUNK_HEIGHT - 2) as f64) as usize
}

fn block_at(noise: &OpenSimplex, wx: i32, y: i32, wz: i32) -> Block {
    if y < 0 || y >= CHUNK_HEIGHT as i32 { return Block::Air; }
    let h = terrain_height(noise, wx, wz) as i32;
    if y > h { Block::Air }
    else if y == h { Block::Grass }
    else if y >= h - 3 { Block::Dirt }
    else { Block::Stone }
}

fn build_voxel_chunk(cx: i32, cz: i32, noise: &OpenSimplex) -> Mesh {
    let mut positions: Vec<[f32; 3]> = Vec::new();
    let mut normals: Vec<[f32; 3]> = Vec::new();
    let mut uvs: Vec<[f32; 2]> = Vec::new();
    let mut colors: Vec<[f32; 4]> = Vec::new();
    let mut indices: Vec<u32> = Vec::new();

    // Emit only faces adjacent to air. Neighbor samples include adjacent chunks,
    // so chunk borders do not create internal walls.
    let faces: [([i32; 3], [[f32; 3]; 4], [f32; 3]); 6] = [
        ([ 1, 0, 0], [[1.,0.,0.],[1.,1.,0.],[1.,1.,1.],[1.,0.,1.]], [ 1.,0.,0.]),
        ([-1, 0, 0], [[0.,0.,1.],[0.,1.,1.],[0.,1.,0.],[0.,0.,0.]], [-1.,0.,0.]),
        ([ 0, 1, 0], [[0.,1.,1.],[1.,1.,1.],[1.,1.,0.],[0.,1.,0.]], [0., 1.,0.]),
        ([ 0,-1, 0], [[0.,0.,0.],[1.,0.,0.],[1.,0.,1.],[0.,0.,1.]], [0.,-1.,0.]),
        ([ 0, 0, 1], [[1.,0.,1.],[1.,1.,1.],[0.,1.,1.],[0.,0.,1.]], [0.,0., 1.]),
        ([ 0, 0,-1], [[0.,0.,0.],[0.,1.,0.],[1.,1.,0.],[1.,0.,0.]], [0.,0.,-1.]),
    ];

    for x in 0..CHUNK_SIZE as i32 {
        for y in 0..CHUNK_HEIGHT as i32 {
            for z in 0..CHUNK_SIZE as i32 {
                let wx = cx * CHUNK_SIZE as i32 + x;
                let wz = cz * CHUNK_SIZE as i32 + z;
                let block = block_at(noise, wx, y, wz);
                if block == Block::Air { continue; }
                for (offset, corners, normal) in faces {
                    if block_at(noise, wx + offset[0], y + offset[1], wz + offset[2]) != Block::Air {
                        continue;
                    }
                    let base = positions.len() as u32;
                    for corner in corners {
                        positions.push([x as f32 + corner[0], y as f32 + corner[1], z as f32 + corner[2]]);
                    }
                    normals.extend([normal; 4]);
                    uvs.extend([[0.,0.],[1.,0.],[1.,1.],[0.,1.]]);
                    colors.extend([block.color(); 4]);
                    indices.extend([base, base+1, base+2, base, base+2, base+3]);
                }
            }
        }
    }

    let mut mesh = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default());
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colors);
    mesh.insert_indices(Indices::U32(indices));
    mesh
}
