//! Block types and the procedurally generated, pixel-art texture atlas.

use bevy::image::{ImageFilterMode, ImageSampler, ImageSamplerDescriptor};
use bevy::prelude::*;
use bevy::math::URect;
use bevy::render::render_resource::{Extent3d, TextureFormat};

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
pub const T_COAL: usize = 14;
pub const T_IRON: usize = 15;
pub const T_GRAVEL: usize = 16;
pub const T_CLAY: usize = 17;
pub const T_SANDSTONE: usize = 18;
pub const T_SLATE: usize = 19;
pub const T_COPPER: usize = 20;
pub const T_MOSS: usize = 21;
pub const TILE_COUNT: usize = 22;
/// Every tile lives in a 32x32 cell with an 8px replicated border so mipmaps never bleed
/// neighbouring tiles into each other.
pub const CELL: usize = 32;
pub const MARGIN: usize = 8;
const MIPS: usize = 4;

/// UV for a point (fu, fv in 0..1) inside a tile.
pub fn tile_uv(tile: usize, fu: f32, fv: f32) -> [f32; 2] {
    [
        (tile as f32 * CELL as f32 + MARGIN as f32 + fu * TILE_PX as f32) / (TILE_COUNT * CELL) as f32,
        (MARGIN as f32 + fv * TILE_PX as f32) / CELL as f32,
    ]
}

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
    Coal = 13,
    Iron = 14,
    Gravel = 15,
    Clay = 16,
    Sandstone = 17,
    Slate = 18,
    Copper = 19,
    Moss = 20,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Face {
    Top,
    Bottom,
    Side,
}

pub const HOTBAR: [Block; 18] = [
    Block::Grass,
    Block::Dirt,
    Block::Stone,
    Block::Cobble,
    Block::Planks,
    Block::Log,
    Block::Leaves,
    Block::Sand,
    Block::Bricks,
    Block::Snow,
    Block::Coal,
    Block::Iron,
    Block::Gravel,
    Block::Clay,
    Block::Sandstone,
    Block::Slate,
    Block::Copper,
    Block::Moss,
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
            13 => Block::Coal,
            14 => Block::Iron,
            15 => Block::Gravel,
            16 => Block::Clay,
            17 => Block::Sandstone,
            18 => Block::Slate,
            19 => Block::Copper,
            20 => Block::Moss,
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
            Block::Coal => T_COAL,
            Block::Iron => T_IRON,
            Block::Gravel => T_GRAVEL,
            Block::Clay => T_CLAY,
            Block::Sandstone => T_SANDSTONE,
            Block::Slate => T_SLATE,
            Block::Copper => T_COPPER,
            Block::Moss => T_MOSS,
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
            Block::Coal => "Coal Ore",
            Block::Iron => "Iron Ore",
            Block::Gravel => "Gravel",
            Block::Clay => "Clay",
            Block::Sandstone => "Sandstone",
            Block::Slate => "Slate",
            Block::Copper => "Copper Ore",
            Block::Moss => "Moss",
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
            Block::Coal => Color::srgb(0.2, 0.2, 0.22),
            Block::Iron => Color::srgb(0.75, 0.6, 0.5),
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
        T_COAL | T_IRON => {
            let spot = hash2(x / 3, y / 3, tile as u32 * 13) > 0.6 && hash2(x, y, 51) > 0.25;
            if spot && tile == T_COAL {
                c([0.10, 0.10, 0.11], 0.8 + n * 0.5)
            } else if spot {
                c([0.82, 0.62, 0.48], 0.85 + n * 0.3)
            } else {
                c([0.50, 0.50, 0.52], 0.85 + n * 0.3)
            }
        }
        T_GRAVEL => c([0.48,0.46,0.45],0.63+n*0.7),
        T_CLAY => c([0.60,0.67,0.72],0.89+n*0.22),
        T_SANDSTONE => c([0.73,0.62,0.42],if y%5==0 {0.73} else {0.91+n*0.16}),
        T_SLATE => c([0.24,0.29,0.34],if y%4==0 {0.74} else {0.85+n*0.27}),
        T_COPPER => if hash2(x/3,y/3,177)>0.65 {c([0.78,0.37,0.23],0.8+n*0.35)} else {c([0.50,0.50,0.52],0.85+n*0.3)},
        T_MOSS => c([0.26,0.46,0.22],0.7+n*0.5),
        T_BEDROCK => c([0.25, 0.25, 0.27], 0.5 + n),
        T_WATER => c([0.20, 0.42, 0.85], 0.92 + n * 0.1),
        _ => c([0.95, 0.97, 1.0], 0.95 + n * 0.1),
    }
}

#[derive(Resource)]
pub struct Atlas {
    pub image: Handle<Image>,
    pub ui_image: Handle<Image>,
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
    let width = CELL * TILE_COUNT;
    let height = CELL;
    let mut level0 = vec![0u8; width * height * 4];
    for t in 0..TILE_COUNT {
        for cy in 0..CELL {
            for cx in 0..CELL {
                let sx = (cx as i32 - MARGIN as i32).clamp(0, TILE_PX as i32 - 1);
                let sy = (cy as i32 - MARGIN as i32).clamp(0, TILE_PX as i32 - 1);
                let p = pixel(t, sx, sy);
                let i = (cy * width + t * CELL + cx) * 4;
                level0[i..i + 4].copy_from_slice(&p);
            }
        }
    }
    // UI uses its own single-mip image, never the world texture's mip chain.
    let mut ui_texture = Image::default();
    ui_texture.data = level0.clone();
    ui_texture.texture_descriptor.size = Extent3d { width: width as u32, height: height as u32, depth_or_array_layers: 1 };
    ui_texture.texture_descriptor.format = TextureFormat::Rgba8UnormSrgb;
    ui_texture.texture_descriptor.mip_level_count = 1;
    ui_texture.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        mag_filter: ImageFilterMode::Nearest, min_filter: ImageFilterMode::Nearest,
        mipmap_filter: ImageFilterMode::Nearest, ..default()
    });
    let ui_image = images.add(ui_texture);
    // Box-filtered mip chain, stored level after level.
    let mut data = level0.clone();
    let (mut w, mut h) = (width, height);
    let mut prev = level0;
    for _ in 1..MIPS {
        let (nw, nh) = ((w / 2).max(1), (h / 2).max(1));
        let mut next = vec![0u8; nw * nh * 4];
        for y in 0..nh {
            for x in 0..nw {
                for ch in 0..4 {
                    let mut sum = 0u32;
                    for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                        let sx = (x * 2 + dx).min(w - 1);
                        let sy = (y * 2 + dy).min(h - 1);
                        sum += prev[(sy * w + sx) * 4 + ch] as u32;
                    }
                    next[(y * nw + x) * 4 + ch] = (sum / 4) as u8;
                }
            }
        }
        data.extend_from_slice(&next);
        prev = next;
        w = nw;
        h = nh;
    }

    let mut image = Image::default();
    image.data = data;
    image.texture_descriptor.size = Extent3d {
        width: width as u32,
        height: height as u32,
        depth_or_array_layers: 1,
    };
    image.texture_descriptor.format = TextureFormat::Rgba8UnormSrgb;
    image.texture_descriptor.mip_level_count = MIPS as u32;
    // Keep atlas sampling deterministic on mobile GPUs. Linear filtering between mip
    // levels can make thin atlas regions and HUD icons shimmer as the camera/UI scale
    // crosses mip boundaries; nearest mip selection avoids that temporal instability.
    image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        mag_filter: ImageFilterMode::Nearest,
        min_filter: ImageFilterMode::Nearest,
        mipmap_filter: ImageFilterMode::Nearest,
        ..default()
    });
    let image = images.add(image);

    let mut layout = TextureAtlasLayout::new_empty(UVec2::new(width as u32, height as u32));
    for t in 0..TILE_COUNT {
        let x = (t * CELL + MARGIN) as u32;
        layout.add_texture(URect::new(x, MARGIN as u32, x + TILE_PX as u32, (MARGIN + TILE_PX) as u32));
    }
    let layout = layouts.add(layout);

    // Unlit: all shading (face direction, ambient occlusion, skylight) is baked into vertex colours
    // like real Minecraft, and the day/night tint is applied through the material colour.
    let solid = materials.add(StandardMaterial {
        base_color_texture: Some(image.clone()),
        unlit: true,
        ..default()
    });
    // Water is deliberately opaque for now. The previous blended, double-sided
    // material did not write depth, so overlapping water surfaces from neighbouring
    // chunk meshes could be sorted differently frame-to-frame on mobile tile GPUs.
    // A stable opaque pass removes that source of water flicker and overdraw.
    let water = materials.add(StandardMaterial {
        base_color: Color::WHITE,
        base_color_texture: Some(image.clone()),
        unlit: true,
        ..default()
    });
    commands.insert_resource(Atlas {
        image,
        ui_image,
        layout,
        solid,
        water,
    });
}
