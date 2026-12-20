//! Block types and the procedurally generated, pixel-art texture atlas.

use bevy::image::{ImageFilterMode, ImageSampler, ImageSamplerDescriptor};
use bevy::prelude::*;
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
pub const T_PINE_LOG: usize = 22;
pub const T_PINE_LEAVES: usize = 23;
pub const T_BIRCH_LOG: usize = 24;
pub const T_BIRCH_LEAVES: usize = 25;
pub const T_PINE_PLANKS: usize = 26;
pub const T_BIRCH_PLANKS: usize = 27;
pub const T_STONE_BRICKS: usize = 28;
pub const T_SAND_BRICKS: usize = 29;
pub const T_BASALT: usize = 30;
pub const T_GRANITE: usize = 31;
pub const T_GOLD: usize = 32;
pub const T_QUARTZ: usize = 33;
pub const T_CRYSTAL: usize = 34;
pub const T_ICE: usize = 35;
pub const T_PACKED_SNOW: usize = 36;
pub const T_TERRACOTTA: usize = 37;
pub const T_LANTERN: usize = 38;
pub const T_BERRY: usize = 39;
pub const TILE_COUNT: usize = 40;
pub const BLOCK_COUNT: usize = 39;
pub const PAGE_COUNT: usize = 4;
/// Every tile lives in a 32x32 cell with an 8px replicated border so mipmaps never bleed
/// neighbouring tiles into each other.
pub const CELL: usize = 32;
pub const MARGIN: usize = 8;
const MIPS: usize = 4;

/// UV for a point (fu, fv in 0..1) inside a tile.
pub fn tile_uv(tile: usize, fu: f32, fv: f32) -> [f32; 2] {
    [
        (tile as f32 * CELL as f32 + MARGIN as f32 + 0.5 + fu * (TILE_PX as f32 - 1.0)) / (TILE_COUNT * CELL) as f32,
        (MARGIN as f32 + 0.5 + fv * (TILE_PX as f32 - 1.0)) / CELL as f32,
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
    PineLog = 21,
    PineLeaves = 22,
    BirchLog = 23,
    BirchLeaves = 24,
    PinePlanks = 25,
    BirchPlanks = 26,
    StoneBricks = 27,
    SandstoneBricks = 28,
    Basalt = 29,
    Granite = 30,
    Gold = 31,
    Quartz = 32,
    Crystal = 33,
    Ice = 34,
    PackedSnow = 35,
    Terracotta = 36,
    Lantern = 37,
    BerryBush = 38,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Face {
    Top,
    Bottom,
    Side,
}

pub const HOTBAR: [Block; 36] = [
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
    Block::PineLog,
    Block::PineLeaves,
    Block::BirchLog,
    Block::BirchLeaves,
    Block::PinePlanks,
    Block::BirchPlanks,
    Block::StoneBricks,
    Block::SandstoneBricks,
    Block::Basalt,
    Block::Granite,
    Block::Gold,
    Block::Quartz,
    Block::Crystal,
    Block::Ice,
    Block::PackedSnow,
    Block::Terracotta,
    Block::Lantern,
    Block::BerryBush,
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
            21 => Block::PineLog,
            22 => Block::PineLeaves,
            23 => Block::BirchLog,
            24 => Block::BirchLeaves,
            25 => Block::PinePlanks,
            26 => Block::BirchPlanks,
            27 => Block::StoneBricks,
            28 => Block::SandstoneBricks,
            29 => Block::Basalt,
            30 => Block::Granite,
            31 => Block::Gold,
            32 => Block::Quartz,
            33 => Block::Crystal,
            34 => Block::Ice,
            35 => Block::PackedSnow,
            36 => Block::Terracotta,
            37 => Block::Lantern,
            38 => Block::BerryBush,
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
            Block::PineLog => if face == Face::Side { T_PINE_LOG } else { T_LOG_TOP },
            Block::PineLeaves => T_PINE_LEAVES,
            Block::BirchLog => if face == Face::Side { T_BIRCH_LOG } else { T_LOG_TOP },
            Block::BirchLeaves => T_BIRCH_LEAVES,
            Block::PinePlanks => T_PINE_PLANKS,
            Block::BirchPlanks => T_BIRCH_PLANKS,
            Block::StoneBricks => T_STONE_BRICKS,
            Block::SandstoneBricks => T_SAND_BRICKS,
            Block::Basalt => T_BASALT,
            Block::Granite => T_GRANITE,
            Block::Gold => T_GOLD,
            Block::Quartz => T_QUARTZ,
            Block::Crystal => T_CRYSTAL,
            Block::Ice => T_ICE,
            Block::PackedSnow => T_PACKED_SNOW,
            Block::Terracotta => T_TERRACOTTA,
            Block::Lantern => T_LANTERN,
            Block::BerryBush => T_BERRY,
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
            Block::PineLog => "Pine Log",
            Block::PineLeaves => "Pine Needles",
            Block::BirchLog => "Birch Log",
            Block::BirchLeaves => "Birch Leaves",
            Block::PinePlanks => "Pine Boards",
            Block::BirchPlanks => "Birch Boards",
            Block::StoneBricks => "Stone Bricks",
            Block::SandstoneBricks => "Sandstone Bricks",
            Block::Basalt => "Basalt",
            Block::Granite => "Granite",
            Block::Gold => "Gold Ore",
            Block::Quartz => "Quartz Ore",
            Block::Crystal => "Amethyst Crystal",
            Block::Ice => "Ice",
            Block::PackedSnow => "Packed Snow",
            Block::Terracotta => "Terracotta",
            Block::Lantern => "Glow Lantern",
            Block::BerryBush => "Berry Bush",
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
        T_PINE_LOG => c([0.29,0.20,0.13],0.68+hash2(x,0,211)*0.40+n*0.12),
        T_PINE_LEAVES => c([0.12,0.31,0.24],0.70+n*0.48),
        T_BIRCH_LOG => if hash2(x/2,y/3,212)>0.78 {c([0.22,0.22,0.20],0.8+n*0.2)} else {c([0.83,0.79,0.67],0.90+n*0.14)},
        T_BIRCH_LEAVES => c([0.53,0.64,0.25],0.75+n*0.45),
        T_PINE_PLANKS | T_BIRCH_PLANKS => {let base=if tile==T_PINE_PLANKS {[0.42,0.28,0.17]} else {[0.78,0.65,0.40]};c(base,if y%4==3 || x==(y/4*5)%16 {0.60} else {0.86+n*0.22})},
        T_STONE_BRICKS | T_SAND_BRICKS => {let base=if tile==T_STONE_BRICKS {[0.46,0.48,0.49]} else {[0.76,0.61,0.36]}; c(base,if y%4==3 || (x+(y/4%2)*4)%8==7 {0.58} else {0.89+n*0.21})},
        T_BASALT => c([0.20,0.22,0.25],0.63+hash2(x/3,0,220)*0.39+n*0.13),
        T_GRANITE => c([0.55,0.37,0.31],0.72+n*0.49),
        T_GOLD | T_QUARTZ | T_CRYSTAL => {let ore=match tile{T_GOLD=>[0.88,0.65,0.21],T_QUARTZ=>[0.87,0.85,0.77],_=>[0.61,0.39,0.83]};if hash2(x/3,y/3,tile as u32*17)>0.60 {c(ore,0.78+n*0.3)} else {c([0.31,0.35,0.39],0.83+n*0.30)}},
        T_ICE => c([0.49,0.75,0.85],if (x+y*2)%11==0 {1.15} else {0.89+n*0.12}),
        T_PACKED_SNOW => c([0.80,0.88,0.94],0.92+n*0.12),
        T_TERRACOTTA => c([0.69,0.36,0.27],0.90+n*0.17),
        T_LANTERN => if x<2 || y<2 || x>13 || y>13 || x==7 || y==7 {c([0.32,0.24,0.15],0.8+n*0.2)} else {c([1.0,0.78,0.33],0.9+n*0.1)},
        T_BERRY => if hash2(x/2,y/2,230)>0.79 {c([0.74,0.12,0.24],0.91+n*0.12)} else {c([0.24,0.48,0.24],0.75+n*0.35)},
        T_BEDROCK => c([0.25, 0.25, 0.27], 0.5 + n),
        T_WATER => c([0.20, 0.42, 0.85], 0.92 + n * 0.1),
        _ => c([0.95, 0.97, 1.0], 0.95 + n * 0.1),
    }
}

fn texture_pixel(config: &crate::launch::LaunchConfig, tile:usize, x:i32, y:i32)->[u8;4] {
    if let Some(rgb)=config.textures.get(&tile) {
        let i=(y as usize*TILE_PX+x as usize)*3;
        if i+2<rgb.len() {return [rgb[i],rgb[i+1],rgb[i+2],255];}
    }
    let mut p=pixel(tile,x,y);
    if config.palette==1 && matches!(tile,T_GRASS_TOP|T_GRASS_SIDE|T_LEAVES|T_BIRCH_LEAVES|T_MOSS) {
        // Original autumn palette, blend rather than overexpose.
        p[0]=((p[0] as u16*2+175)/3) as u8;
        p[1]=((p[1] as u16*2+107)/3) as u8;
    } else if config.palette==2 && matches!(tile,T_STONE|T_COBBLE|T_SLATE|T_SAND|T_SANDSTONE|T_SAND_BRICKS) {
        p[0]=((p[0] as u16*2+123)/3) as u8;
        p[1]=((p[1] as u16*2+175)/3) as u8;
        p[2]=((p[2] as u16*2+192)/3) as u8;
    }
    p
}

#[derive(Resource)]
pub struct Atlas {
    pub image: Handle<Image>,
    pub ui_tiles: Vec<Handle<Image>>,
    pub solid: Handle<StandardMaterial>,
    pub water: Handle<StandardMaterial>,
    pub water_rgb: Vec3,
}

pub fn setup_atlas(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    config: Res<crate::launch::LaunchConfig>,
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
                let p = texture_pixel(&config, t, sx, sy);
                let i = (cy * width + t * CELL + cx) * 4;
                level0[i..i + 4].copy_from_slice(&p);
            }
        }
    }
    // A separate 16x16 single-mip texture per icon: no atlas subrect sampling on the HUD.
    let mut ui_tiles = Vec::with_capacity(TILE_COUNT);
    for t in 0..TILE_COUNT {
        let mut tex = Image::default();
        tex.data = Vec::with_capacity(TILE_PX*TILE_PX*4);
        for y in 0..TILE_PX { for x in 0..TILE_PX { tex.data.extend_from_slice(&texture_pixel(&config,t,x as i32,y as i32)); } }
        tex.texture_descriptor.size = Extent3d { width: TILE_PX as u32, height: TILE_PX as u32, depth_or_array_layers: 1 };
        tex.texture_descriptor.format = TextureFormat::Rgba8UnormSrgb;
        tex.texture_descriptor.mip_level_count = 1;
        tex.sampler = ImageSampler::nearest();
        ui_tiles.push(images.add(tex));
    }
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
    let mut water_rgb=Vec3::new(0.22,0.46,0.72);
    if let Some(rgb)=config.textures.get(&T_WATER) {
        let mut sum=Vec3::ZERO;for px in rgb.chunks_exact(3){sum+=Vec3::new(px[0] as f32,px[1] as f32,px[2] as f32);}
        water_rgb=sum/(TILE_PX*TILE_PX) as f32/255.0;
    }
    let water = materials.add(StandardMaterial {
        base_color: Color::srgb(water_rgb.x,water_rgb.y,water_rgb.z),
        base_color_texture: None,
        unlit: true,
        ..default()
    });
    commands.insert_resource(Atlas {
        image,
        ui_tiles,
        solid,
        water,water_rgb,
    });
}

