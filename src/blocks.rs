//! Block types and the procedurally generated, pixel-art texture atlas.

use bevy::asset::RenderAssetUsages;
use bevy::image::ImageSampler;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

pub const TILE_PX: usize = 16;
pub const T_GRASS_TOP: usize = 0;
pub const T_GRASS_SIDE: usize = 1;
pub const T_DIRT: usize = 2;
pub const T_STONE: usize = 3;
pub const T_COBBLE: usize = 4;
pub const T_SAND: usize = 5;
pub const T_LOG_SIDE: usize = 6;
pub const T_LOG_TOP: usize = 7;
pub const T_LEAVES: usize = 8;
pub const T_PLANKS: usize = 9;
pub const T_BRICKS: usize = 10;
pub const T_BEDROCK: usize = 11;
pub const T_WATER: usize = 12;
pub const T_SNOW: usize = 13;
pub const TILE_COUNT: usize = 14;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
#[repr(u8)]
pub enum Block {
    Air = 0,
    Grass = 1,
    Dirt = 2,
    Stone = 3,
    Cobble = 4,
    Sand = 5,
    Log = 6,
    Leaves = 7,
    Planks = 8,
    Bricks = 9,
    Water = 10,
    Bedrock = 11,
    Snow = 12,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Face {
    Top,
    Bottom,
    Side,
}

pub const HOTBAR: [Block; 9] = [
    Block::Grass,
    Block::Dirt,
    Block::Stone,
    Block::Cobble,
    Block::Planks,
    Block::Log,
    Block::Leaves,
    Block::Sand,
    Block::Bricks,
];

impl Block {
    pub fn from_u8(v: u8) -> Block {
        match v {
            1 => Block::Grass,
            2 => Block::Dirt,
            3 => Block::Stone,
            4 => Block::Cobble,
            5 => Block::Sand,
            6 => Block::Log,
            7 => Block::Leaves,
            8 => Block::Planks,
            9 => Block::Bricks,
            10 => Block::Water,
            11 => Block::Bedrock,
            12 => Block::Snow,
            _ => Block::Air,
        }
    }

    /// Solid blocks stop the player and hide the faces behind them.
    pub fn is_solid(self) -> bool {
        !matches!(self, Block::Air | Block::Water)
    }

    pub fn is_breakable(self) -> bool {
        !matches!(self, Block::Air | Block::Water | Block::Bedrock)
    }

    pub fn tile(self, face: Face) -> usize {
        match self {
            Block::Grass => match face {
                Face::Top => T_GRASS_TOP,
                Face::Bottom => T_DIRT,
                Face::Side => T_GRASS_SIDE,
            },
            Block::Log => match face {
                Face::Side => T_LOG_SIDE,
                _ => T_LOG_TOP,
            },
            Block::Dirt => T_DIRT,
            Block::Stone => T_STONE,
            Block::Cobble => T_COBBLE,
            Block::Sand => T_SAND,
            Block::Leaves => T_LEAVES,
            Block::Planks => T_PLANKS,
            Block::Bricks => T_BRICKS,
            Block::Water => T_WATER,
            Block::Bedrock => T_BEDROCK,
            Block::Snow => T_SNOW,
            Block::Air => T_STONE,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Block::Air => "Air",
            Block::Grass => "Grass Block",
            Block::Dirt => "Dirt",
            Block::Stone => "Stone",
            Block::Cobble => "Cobblestone",
            Block::Sand => "Sand",
            Block::Log => "Oak Log",
            Block::Leaves => "Oak Leaves",
            Block::Planks => "Oak Planks",
            Block::Bricks => "Bricks",
            Block::Water => "Water",
            Block::Bedrock => "Bedrock",
            Block::Snow => "Snow",
        }
    }

    pub fn particle_color(self) -> Color {
        match self {
            Block::Grass => Color::srgb(0.36, 0.64, 0.22),
            Block::Dirt => Color::srgb(0.47, 0.32, 0.20),
            Block::Stone | Block::Cobble => Color::srgb(0.5, 0.5, 0.52),
            Block::Sand => Color::srgb(0.86, 0.80, 0.58),
            Block::Log => Color::srgb(0.42, 0.31, 0.19),
            Block::Leaves => Color::srgb(0.22, 0.52, 0.16),
            Block::Planks => Color::srgb(0.68, 0.53, 0.32),
            Block::Bricks => Color::srgb(0.60, 0.27, 0.21),
            Block::Snow => Color::srgb(0.95, 0.97, 1.0),
            _ => Color::srgb(0.3, 0.3, 0.3),
        }
    }
}

/// Deterministic 0..1 hash used for textures, trees and particles.
pub fn hash2(x: i32, y: i32, seed: u32) -> f32 {
    let mut h = (x as u32).wrapping_mul(0x9E37_79B1)
        ^ (y as u32).wrapping_mul(0x85EB_CA77)
        ^ seed.wrapping_mul(0xC2B2_AE3D);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^= h >> 12;
    h = h.wrapping_mul(0x297A_2D39);
    h ^= h >> 15;
    (h & 0xFFFF) as f32 / 65535.0
}

fn c(base: [f32; 3], k: f32) -> [u8; 4] {
    [
        (base[0] * k * 255.0).clamp(0.0, 255.0) as u8,
        (base[1] * k * 255.0).clamp(0.0, 255.0) as u8,
        (base[2] * k * 255.0).clamp(0.0, 255.0) as u8,
        255,
    ]
}

fn pixel(tile: usize, x: i32, y: i32) -> [u8; 4] {
    let n = hash2(x, y, tile as u32 + 1);
    let grass = [0.36, 0.64, 0.22];
    let dirt = [0.47, 0.32, 0.20];
    match tile {
        T_GRASS_TOP => c(grass, 0.85 + n * 0.3),
        T_DIRT => c(dirt, 0.8 + n * 0.4),
        T_GRASS_SIDE => {
            let depth = 3 + (hash2(x, 7, 9) * 2.0) as i32;
            if y < depth {
                c(grass, 0.85 + n * 0.3)
            } else {
                c(dirt, 0.8 + n * 0.4)
            }
        }
        T_STONE => c([0.50, 0.50, 0.52], 0.85 + n * 0.3),
        T_COBBLE => {
            let row = y / 5;
            let col = (x + row * 2) % 5;
            if y % 5 == 0 || col == 0 {
                c([0.32, 0.32, 0.33], 0.9 + n * 0.2)
            } else {
                let cell = hash2((x + row * 2) / 5, row, 33);
                c([0.52, 0.52, 0.54], 0.75 + cell * 0.4 + n * 0.1)
            }
        }
        T_SAND => c([0.86, 0.80, 0.58], 0.92 + n * 0.16),
        T_LOG_SIDE => {
            let s = hash2(x, 0, 5);
            c([0.42, 0.31, 0.19], 0.7 + s * 0.4 + n * 0.1)
        }
        T_LOG_TOP => {
            let dx = (x as f32 - 7.5).abs();
            let dy = (y as f32 - 7.5).abs();
            let d = dx.max(dy);
            if d >= 7.0 {
                c([0.40, 0.30, 0.18], 0.85 + n * 0.2)
            } else if (d as i32) % 2 == 0 {
                c([0.70, 0.55, 0.34], 0.9 + n * 0.15)
            } else {
                c([0.58, 0.44, 0.26], 0.9 + n * 0.15)
            }
        }
        T_LEAVES => {
            let k = if n < 0.25 { 0.55 } else { 0.85 + n * 0.3 };
            c([0.22, 0.52, 0.16], k)
        }
        T_PLANKS => {
            let board = y / 4;
            let joint = (hash2(0, board, 3) * 16.0) as i32;
            if y % 4 == 3 || x == joint {
                c([0.68, 0.53, 0.32], 0.65)
            } else {
                c([0.68, 0.53, 0.32], 0.9 + n * 0.15)
            }
        }
        T_BRICKS => {
            let row = y / 4;
            let off = (row % 2) * 4;
            if y % 4 == 3 || (x + off) % 8 == 7 {
                c([0.72, 0.72, 0.70], 0.9 + n * 0.1)
            } else {
                c([0.60, 0.27, 0.21], 0.8 + n * 0.4)
            }
        }
        T_BEDROCK => c([0.25, 0.25, 0.27], 0.5 + n),
        T_WATER => c([0.20, 0.42, 0.85], 0.92 + n * 0.1),
        _ => c([0.95, 0.97, 1.0], 0.95 + n * 0.1),
    }
}

#[derive(Resource)]
pub struct Atlas {
    pub image: Handle<Image>,
    pub layout: Handle<TextureAtlasLayout>,
    pub solid: Handle<StandardMaterial>,
    pub water: Handle<StandardMaterial>,
}

pub fn setup_atlas(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    mut layouts: ResMut<Assets<TextureAtlasLayout>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let width = TILE_PX * TILE_COUNT;
    let height = TILE_PX;
    let mut data = vec![0u8; width * height * 4];
    for t in 0..TILE_COUNT {
        for y in 0..TILE_PX {
            for x in 0..TILE_PX {
                let p = pixel(t, x as i32, y as i32);
                let i = (y * width + t * TILE_PX + x) * 4;
                data[i..i + 4].copy_from_slice(&p);
            }
        }
    }
    let mut image = Image::new(
        Extent3d {
            width: width as u32,
            height: height as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    );
    image.sampler = ImageSampler::nearest();
    let image = images.add(image);
    let layout = layouts.add(TextureAtlasLayout::from_grid(
        UVec2::new(TILE_PX as u32, TILE_PX as u32),
        TILE_COUNT as u32,
        1,
        None,
        None,
    ));
    let solid = materials.add(StandardMaterial {
        base_color_texture: Some(image.clone()),
        perceptual_roughness: 1.0,
        reflectance: 0.0,
        ..default()
    });
    let water = materials.add(StandardMaterial {
        base_color: Color::srgba(1.0, 1.0, 1.0, 0.7),
        base_color_texture: Some(image.clone()),
        alpha_mode: AlphaMode::Blend,
        perceptual_roughness: 0.3,
        reflectance: 0.2,
        cull_mode: None,
        double_sided: true,
        ..default()
    });
    commands.insert_resource(Atlas {
        image,
        layout,
        solid,
        water,
    });
}
