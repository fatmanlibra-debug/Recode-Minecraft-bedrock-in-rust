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
pub const T_KELP: usize = 40;
pub const T_SEAGRASS: usize = 41;
pub const T_AMBER_CORAL: usize = 42;
pub const T_ROSE_CORAL: usize = 43;
pub const T_INDIGO_CORAL: usize = 44;
pub const T_SHELL: usize = 45;
pub const T_PEARL: usize = 46;
pub const T_REEF_STONE: usize = 47;
pub const T_REEF_BRICK: usize = 48;
pub const T_TIDE_CRYSTAL: usize = 49;
pub const T_SEA_LAMP: usize = 50;
pub const T_SALTSTONE: usize = 51;
pub const T_DRIFTWOOD: usize = 52;
pub const T_WOVEN_REED: usize = 53;
pub const T_AIR_BELL: usize = 54;
pub const T_DIVE_MASK: usize = 55;
pub const T_FISH: usize = 56;
pub const T_DRIED_FISH: usize = 57;
pub const T_RAFT: usize = 58;
pub const T_FISHING_ROD: usize = 59;
pub const T_SPONGE: usize = 60;
pub const T_WET_SPONGE: usize = 61;
pub const T_SHELL_TILE: usize = 62;
pub const T_ROPE: usize = 63;
pub const T_ANCHOR: usize = 64;
pub const T_BARNACLE_STONE: usize = 65;
pub const T_SEA_SALT: usize = 66;
pub const T_EMBERSTONE: usize = 67;
pub const T_CINDERBRICK: usize = 68;
pub const T_SOOT: usize = 69;
pub const T_CHARCOAL: usize = 70;
pub const T_FORGE_LAMP: usize = 71;
pub const T_ASH: usize = 72;
pub const T_SLAGGLASS: usize = 73;
pub const T_KILNCLAY: usize = 74;
pub const T_EMBER_CRYSTAL: usize = 75;
pub const T_CEDAR_LOG_SIDE: usize = 76;
pub const T_CEDAR_LOG_TOP: usize = 77;
pub const T_CEDAR_PLANKS: usize = 78;
pub const T_THATCH: usize = 79;
pub const T_WATTLE: usize = 80;
pub const T_HEDGE: usize = 81;
pub const T_BLOSSOM_HEDGE: usize = 82;
pub const T_FLAGSTONE: usize = 83;
pub const T_RUSHMAT: usize = 84;
pub const T_PEAT: usize = 85;
pub const T_INDIGO_TILE: usize = 86;
pub const T_SAFFRON_TILE: usize = 87;
pub const T_VERDANT_TILE: usize = 88;
pub const T_CRIMSON_TILE: usize = 89;
pub const T_IVORY_TILE: usize = 90;
pub const T_MOSAIC: usize = 91;
pub const T_BRASS: usize = 92;
pub const T_PEWTER: usize = 93;
pub const T_BEACON: usize = 94;
pub const TILE_COUNT: usize = 95;
pub const BLOCK_COUNT: usize = 93;
pub const PAGE_COUNT: usize = 10;
/// Every tile lives in a 32x32 cell with an 8px replicated border so mipmaps never bleed
/// neighbouring tiles into each other.
pub const CELL: usize = 32;
const ATLAS_COLS:usize=34;
const ATLAS_ROWS:usize=(TILE_COUNT+ATLAS_COLS-1)/ATLAS_COLS;
pub const MARGIN: usize = 8;
const MIPS: usize = 4;

/// UV for a point (fu, fv in 0..1) inside a tile.
pub fn tile_uv(tile: usize, fu: f32, fv: f32) -> [f32; 2] {
    [
        ((tile%ATLAS_COLS) as f32 * CELL as f32 + MARGIN as f32 + 0.5 + fu * (TILE_PX as f32 - 1.0)) / (ATLAS_COLS * CELL) as f32,
        ((tile/ATLAS_COLS) as f32*CELL as f32+MARGIN as f32 + 0.5 + fv * (TILE_PX as f32 - 1.0)) / (ATLAS_ROWS*CELL) as f32,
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
    Kelp = 39,
    Seagrass = 40,
    AmberCoral = 41,
    RoseCoral = 42,
    IndigoCoral = 43,
    Shell = 44,
    Pearl = 45,
    ReefStone = 46,
    ReefBrick = 47,
    TideCrystal = 48,
    SeaLamp = 49,
    Saltstone = 50,
    Driftwood = 51,
    WovenReed = 52,
    AirBell = 53,
    DiveMask = 54,
    Fish = 55,
    DriedFish = 56,
    Raft = 57,
    FishingRod = 58,
    Sponge = 59,
    WetSponge = 60,
    ShellTile = 61,
    Rope = 62,
    Anchor = 63,
    BarnacleStone = 64,
    SeaSalt = 65,
    Emberstone = 66,
    Cinderbrick = 67,
    Soot = 68,
    Charcoal = 69,
    ForgeLamp = 70,
    Ash = 71,
    Slagglass = 72,
    Kilnclay = 73,
    EmberCrystal = 74,
    CedarLog = 75,
    CedarPlanks = 76,
    Thatch = 77,
    Wattle = 78,
    Hedge = 79,
    BlossomHedge = 80,
    Flagstone = 81,
    Rushmat = 82,
    Peat = 83,
    IndigoTile = 84,
    SaffronTile = 85,
    VerdantTile = 86,
    CrimsonTile = 87,
    IvoryTile = 88,
    Mosaic = 89,
    Brass = 90,
    Pewter = 91,
    Beacon = 92,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Face {
    Top,
    Bottom,
    Side,
}

pub const HOTBAR: [Block; PAGE_COUNT * 9] = [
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
    Block::Kelp,
    Block::Seagrass,
    Block::AmberCoral,
    Block::RoseCoral,
    Block::IndigoCoral,
    Block::Shell,
    Block::Pearl,
    Block::ReefStone,
    Block::ReefBrick,
    Block::TideCrystal,
    Block::SeaLamp,
    Block::Saltstone,
    Block::Driftwood,
    Block::WovenReed,
    Block::AirBell,
    Block::DiveMask,
    Block::Fish,
    Block::DriedFish,
    Block::Raft,
    Block::FishingRod,
    Block::Sponge,
    Block::WetSponge,
    Block::ShellTile,
    Block::Rope,
    Block::Anchor,
    Block::BarnacleStone,
    Block::SeaSalt,
    Block::Emberstone,
    Block::Cinderbrick,
    Block::Soot,
    Block::Charcoal,
    Block::ForgeLamp,
    Block::Ash,
    Block::Slagglass,
    Block::Kilnclay,
    Block::EmberCrystal,
    Block::CedarLog,
    Block::CedarPlanks,
    Block::Thatch,
    Block::Wattle,
    Block::Hedge,
    Block::BlossomHedge,
    Block::Flagstone,
    Block::Rushmat,
    Block::Peat,
    Block::IndigoTile,
    Block::SaffronTile,
    Block::VerdantTile,
    Block::CrimsonTile,
    Block::IvoryTile,
    Block::Mosaic,
    Block::Brass,
    Block::Pewter,
    Block::Beacon,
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
            39 => Block::Kelp,
            40 => Block::Seagrass,
            41 => Block::AmberCoral,
            42 => Block::RoseCoral,
            43 => Block::IndigoCoral,
            44 => Block::Shell,
            45 => Block::Pearl,
            46 => Block::ReefStone,
            47 => Block::ReefBrick,
            48 => Block::TideCrystal,
            49 => Block::SeaLamp,
            50 => Block::Saltstone,
            51 => Block::Driftwood,
            52 => Block::WovenReed,
            53 => Block::AirBell,
            54 => Block::DiveMask,
            55 => Block::Fish,
            56 => Block::DriedFish,
            57 => Block::Raft,
            58 => Block::FishingRod,
            59 => Block::Sponge,
            60 => Block::WetSponge,
            61 => Block::ShellTile,
            62 => Block::Rope,
            63 => Block::Anchor,
            64 => Block::BarnacleStone,
            65 => Block::SeaSalt,
            66 => Block::Emberstone,
            67 => Block::Cinderbrick,
            68 => Block::Soot,
            69 => Block::Charcoal,
            70 => Block::ForgeLamp,
            71 => Block::Ash,
            72 => Block::Slagglass,
            73 => Block::Kilnclay,
            74 => Block::EmberCrystal,
            75 => Block::CedarLog,
            76 => Block::CedarPlanks,
            77 => Block::Thatch,
            78 => Block::Wattle,
            79 => Block::Hedge,
            80 => Block::BlossomHedge,
            81 => Block::Flagstone,
            82 => Block::Rushmat,
            83 => Block::Peat,
            84 => Block::IndigoTile,
            85 => Block::SaffronTile,
            86 => Block::VerdantTile,
            87 => Block::CrimsonTile,
            88 => Block::IvoryTile,
            89 => Block::Mosaic,
            90 => Block::Brass,
            91 => Block::Pewter,
            92 => Block::Beacon,
            _ => Block::Air,
        }
    }

    /// Solid blocks stop the player and hide the faces behind them.
    pub fn is_solid(self) -> bool {
        !matches!(self, Block::Air | Block::Water) && !self.is_aquatic_plant() && !self.is_item()
    }

    /// Waterlogged flora occupies water without obstructing swimming.
    pub fn is_aquatic_plant(self) -> bool { matches!(self, Self::Kelp | Self::Seagrass | Self::AmberCoral | Self::RoseCoral | Self::IndigoCoral | Self::Shell) }
    pub fn is_water(self) -> bool { self == Self::Water || self.is_aquatic_plant() }
    pub fn is_item(self) -> bool { matches!(self, Self::Pearl | Self::DiveMask | Self::Fish | Self::DriedFish | Self::Raft | Self::FishingRod | Self::SeaSalt) }
    pub fn is_placeable(self) -> bool { !self.is_item() && !matches!(self,Self::Air|Self::Bedrock|Self::Water) }
    pub fn is_luminous(self) -> bool { matches!(self,Self::Lantern|Self::SeaLamp|Self::ForgeLamp|Self::EmberCrystal|Self::Beacon) }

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
            Block::Kelp => T_KELP,
            Block::Seagrass => T_SEAGRASS,
            Block::AmberCoral => T_AMBER_CORAL,
            Block::RoseCoral => T_ROSE_CORAL,
            Block::IndigoCoral => T_INDIGO_CORAL,
            Block::Shell => T_SHELL,
            Block::Pearl => T_PEARL,
            Block::ReefStone => T_REEF_STONE,
            Block::ReefBrick => T_REEF_BRICK,
            Block::TideCrystal => T_TIDE_CRYSTAL,
            Block::SeaLamp => T_SEA_LAMP,
            Block::Saltstone => T_SALTSTONE,
            Block::Driftwood => T_DRIFTWOOD,
            Block::WovenReed => T_WOVEN_REED,
            Block::AirBell => T_AIR_BELL,
            Block::DiveMask => T_DIVE_MASK,
            Block::Fish => T_FISH,
            Block::DriedFish => T_DRIED_FISH,
            Block::Raft => T_RAFT,
            Block::FishingRod => T_FISHING_ROD,
            Block::Sponge => T_SPONGE,
            Block::WetSponge => T_WET_SPONGE,
            Block::ShellTile => T_SHELL_TILE,
            Block::Rope => T_ROPE,
            Block::Anchor => T_ANCHOR,
            Block::BarnacleStone => T_BARNACLE_STONE,
            Block::SeaSalt => T_SEA_SALT,
            Block::Emberstone => T_EMBERSTONE,
            Block::Cinderbrick => T_CINDERBRICK,
            Block::Soot => T_SOOT,
            Block::Charcoal => T_CHARCOAL,
            Block::ForgeLamp => T_FORGE_LAMP,
            Block::Ash => T_ASH,
            Block::Slagglass => T_SLAGGLASS,
            Block::Kilnclay => T_KILNCLAY,
            Block::EmberCrystal => T_EMBER_CRYSTAL,
            Block::CedarLog => match face { Face::Side => T_CEDAR_LOG_SIDE, _ => T_CEDAR_LOG_TOP },
            Block::CedarPlanks => T_CEDAR_PLANKS,
            Block::Thatch => T_THATCH,
            Block::Wattle => T_WATTLE,
            Block::Hedge => T_HEDGE,
            Block::BlossomHedge => T_BLOSSOM_HEDGE,
            Block::Flagstone => T_FLAGSTONE,
            Block::Rushmat => T_RUSHMAT,
            Block::Peat => T_PEAT,
            Block::IndigoTile => T_INDIGO_TILE,
            Block::SaffronTile => T_SAFFRON_TILE,
            Block::VerdantTile => T_VERDANT_TILE,
            Block::CrimsonTile => T_CRIMSON_TILE,
            Block::IvoryTile => T_IVORY_TILE,
            Block::Mosaic => T_MOSAIC,
            Block::Brass => T_BRASS,
            Block::Pewter => T_PEWTER,
            Block::Beacon => T_BEACON,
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
            Block::Kelp => "Kelp",
            Block::Seagrass => "Sea Grass",
            Block::AmberCoral => "Amber Coral",
            Block::RoseCoral => "Rose Coral",
            Block::IndigoCoral => "Indigo Coral",
            Block::Shell => "Spiral Shell",
            Block::Pearl => "Pearl",
            Block::ReefStone => "Reef Stone",
            Block::ReefBrick => "Reef Masonry",
            Block::TideCrystal => "Tide Crystal",
            Block::SeaLamp => "Sea Lamp",
            Block::Saltstone => "Saltstone",
            Block::Driftwood => "Driftwood",
            Block::WovenReed => "Woven Reed",
            Block::AirBell => "Air Bell",
            Block::DiveMask => "Dive Mask",
            Block::Fish => "Silverfin Catch",
            Block::DriedFish => "Cured Fish",
            Block::Raft => "Reed Raft",
            Block::FishingRod => "Fishing Rod",
            Block::Sponge => "Dry Sponge",
            Block::WetSponge => "Soaked Sponge",
            Block::ShellTile => "Shell Mosaic",
            Block::Rope => "Braided Rope",
            Block::Anchor => "Iron Anchor",
            Block::BarnacleStone => "Barnacle Stone",
            Block::SeaSalt => "Sea Salt",
            Block::Emberstone => "Emberstone",
            Block::Cinderbrick => "Cinder Brick",
            Block::Soot => "Soot Block",
            Block::Charcoal => "Charcoal Block",
            Block::ForgeLamp => "Forge Lamp",
            Block::Ash => "Ash Bed",
            Block::Slagglass => "Slagglass",
            Block::Kilnclay => "Kiln Clay",
            Block::EmberCrystal => "Ember Crystal",
            Block::CedarLog => "Cedar Log",
            Block::CedarPlanks => "Cedar Planks",
            Block::Thatch => "Thatch",
            Block::Wattle => "Wattle Panel",
            Block::Hedge => "Hedge",
            Block::BlossomHedge => "Blossom Hedge",
            Block::Flagstone => "Flagstone",
            Block::Rushmat => "Rush Mat",
            Block::Peat => "Peat",
            Block::IndigoTile => "Indigo Tile",
            Block::SaffronTile => "Saffron Tile",
            Block::VerdantTile => "Verdant Tile",
            Block::CrimsonTile => "Crimson Tile",
            Block::IvoryTile => "Ivory Tile",
            Block::Mosaic => "Glazed Mosaic",
            Block::Brass => "Brass Block",
            Block::Pewter => "Pewter Block",
            Block::Beacon => "Hearth Beacon",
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
        T_KELP => c([0.17,0.43,0.22],if x%5==0 || (x+y/3)%7<2 {0.65} else {0.88+n*0.24}),
        T_SEAGRASS => c([0.32,0.62,0.32],if (x+y/4)%4==0 {0.64} else {0.9+n*0.20}),
        T_AMBER_CORAL => c([0.83,0.45,0.2],if hash2(x/2,y/2,401)<0.32 {0.58} else {0.84+n*0.32}),
        T_ROSE_CORAL => c([0.73,0.27,0.42],if hash2(x/2,y/2,402)<0.32 {0.58} else {0.84+n*0.32}),
        T_INDIGO_CORAL => c([0.39,0.37,0.73],if hash2(x/2,y/2,403)<0.32 {0.58} else {0.84+n*0.32}),
        T_SHELL => c([0.88,0.76,0.6],if (x+y*2)%5==0 {0.69} else {0.87+n*0.18}),
        T_PEARL => c([0.85,0.92,0.91],0.78+n*0.22),
        T_REEF_STONE => c([0.28,0.52,0.48],if hash2(x/3,y/3,404)<0.30 {0.68} else {0.83+n*0.33}),
        T_REEF_BRICK => c([0.3,0.6,0.57],if y%4==3 || (x+(y/4%2)*4)%8==7 {0.55} else {0.89+n*0.20}),
        T_TIDE_CRYSTAL => c([0.33,0.75,0.79],if (x+y*2)%7==0 {1.12} else {0.78+n*0.22}),
        T_SEA_LAMP => c([0.47,0.82,0.7],if x<2 || y<2 || x>13 || y>13 {0.49} else {0.94+n*0.07}),
        T_SALTSTONE => c([0.73,0.8,0.77],0.85+n*0.23),
        T_DRIFTWOOD => c([0.45,0.35,0.26],if y%5==0 {0.63} else {0.76+hash2(x,0,405)*0.35+n*0.13}),
        T_WOVEN_REED => c([0.47,0.6,0.32],if (x+y)%4==0 {0.63} else {0.91+n*0.12}),
        T_AIR_BELL => c([0.57,0.67,0.75],if x<2||x>13||y<2||y>13||y%6==0 {0.55} else {0.9+n*0.13}),
        T_DIVE_MASK => c([0.24,0.4,0.49],if x>2 && x<13 && y>4 && y<11 {1.45} else {0.8+n*0.2}),
        T_FISH => c([0.48,0.65,0.77],if (x+y)%4==0 {0.77} else {0.95+n*0.14}),
        T_DRIED_FISH => c([0.73,0.5,0.33],if y%4==0 {0.67} else {0.87+n*0.24}),
        T_RAFT => c([0.61,0.47,0.32],if y%5==0 {0.57}else{0.86+n*0.23}),
        T_FISHING_ROD => c([0.48,0.34,0.21],if (x+y)%6==0 {1.12}else{0.74+n*0.2}),
        T_SPONGE => c([0.82,0.72,0.3],if n<0.22{0.52}else{0.90+n*0.13}),
        T_WET_SPONGE => c([0.52,0.6,0.26],if n<0.22{0.55}else{0.84+n*0.23}),
        T_SHELL_TILE => c([0.84,0.75,0.66],if x%4==0||y%4==0 {0.65}else{0.88+n*0.21}),
        T_ROPE => c([0.53,0.42,0.26],if (x+y*2)%5<2 {0.71}else{0.91+n*0.16}),
        T_ANCHOR => c([0.4,0.45,0.48],if x<3||x>12||y<3||y>12 {0.67}else{0.89+n*0.23}),
        T_BARNACLE_STONE => c([0.49,0.58,0.55],if hash2(x/3,y/3,416)>0.63{1.28}else{0.70+n*0.27}),
        T_SEA_SALT => c([0.88,0.89,0.8],0.85+n*0.18),
        T_EMBERSTONE => c([0.30,0.13,0.10],if hash2(x/2,y/2,501)>0.80 {1.7}else{0.75+n*0.3}),
        T_CINDERBRICK => c([0.22,0.17,0.16],if y%4==3 || (x+(y/4%2)*4)%8==7 {0.55}else{0.85+n*0.25}),
        T_SOOT => c([0.10,0.10,0.11],0.7+n*0.6),
        T_CHARCOAL => c([0.14,0.13,0.13],if (x+y)%5==0 {1.5}else{0.7+n*0.5}),
        T_FORGE_LAMP => if x<2||y<2||x>13||y>13||x==7||y==7 {c([0.25,0.12,0.08],0.8+n*0.2)} else {c([1.0,0.52,0.18],0.9+n*0.1)},
        T_ASH => c([0.66,0.65,0.63],0.82+n*0.3),
        T_SLAGGLASS => c([0.16,0.20,0.24],if (x+y*2)%9==0 {1.9}else{0.75+n*0.3}),
        T_KILNCLAY => c([0.74,0.48,0.32],if y%6==0 {0.75}else{0.88+n*0.2}),
        T_EMBER_CRYSTAL => c([0.95,0.45,0.20],if (x+y*2)%7==0 {1.15}else{0.78+n*0.22}),
        T_CEDAR_LOG_SIDE => c([0.45,0.24,0.18],0.68+hash2(x,0,510)*0.40+n*0.12),
        T_CEDAR_LOG_TOP => c([0.62,0.38,0.28],if (x-8).abs().max((y-8).abs())%3==0 {0.70}else{0.95+n*0.10}),
        T_CEDAR_PLANKS => c([0.62,0.36,0.27],if y%4==3 || x==(y/4*7)%16 {0.62}else{0.86+n*0.22}),
        T_THATCH => c([0.78,0.66,0.34],if (x*3+y)%6<2 {0.70}else{0.90+n*0.20}),
        T_WATTLE => c([0.54,0.41,0.27],if (x+y)%4==0 || (x+16-y)%4==0 {0.65}else{0.88+n*0.20}),
        T_HEDGE => c([0.16,0.40,0.18],0.65+n*0.55),
        T_BLOSSOM_HEDGE => if hash2(x/2,y/2,520)>0.80 {c([0.93,0.62,0.72],0.95+n*0.1)} else {c([0.16,0.40,0.18],0.65+n*0.55)},
        T_FLAGSTONE => c([0.52,0.52,0.50],if x%8==0 || y%8==0 {0.62}else{0.85+n*0.20}),
        T_RUSHMAT => c([0.62,0.58,0.30],if y%3==0 {0.68}else{0.90+n*0.15}),
        T_PEAT => c([0.22,0.15,0.10],0.70+n*0.60),
        T_INDIGO_TILE | T_SAFFRON_TILE | T_VERDANT_TILE | T_CRIMSON_TILE | T_IVORY_TILE => {
            let base=match tile {T_INDIGO_TILE=>[0.22,0.27,0.62],T_SAFFRON_TILE=>[0.93,0.70,0.18],T_VERDANT_TILE=>[0.22,0.55,0.34],T_CRIMSON_TILE=>[0.65,0.16,0.20],_=>[0.92,0.89,0.80]};
            c(base,if x==0||y==0||x==15||y==15 {0.70}else{0.95+n*0.08})
        }
        T_MOSAIC => {
            let cell=hash2(x/4,y/4,530);
            let base=if cell<0.25 {[0.22,0.27,0.62]} else if cell<0.5 {[0.93,0.70,0.18]} else if cell<0.75 {[0.22,0.55,0.34]} else {[0.65,0.16,0.20]};
            c(base,if x%4==0||y%4==0 {0.60}else{0.90+n*0.12})
        }
        T_BRASS => c([0.78,0.62,0.22],if x<2||x>13||y<2||y>13 {0.70}else{0.92+n*0.12}),
        T_PEWTER => c([0.62,0.64,0.68],if (x+y)%8==0 {0.78}else{0.88+n*0.14}),
        T_BEACON => c([0.85,0.95,1.0],if x<3||x>12||y<3||y>12 {0.55}else{1.0+n*0.05}),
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
    let width = CELL * ATLAS_COLS;
    let height = CELL * ATLAS_ROWS;
    let mut level0 = vec![0u8; width * height * 4];
    for t in 0..TILE_COUNT {
        for cy in 0..CELL {
            for cx in 0..CELL {
                let sx = (cx as i32 - MARGIN as i32).clamp(0, TILE_PX as i32 - 1);
                let sy = (cy as i32 - MARGIN as i32).clamp(0, TILE_PX as i32 - 1);
                let p = texture_pixel(&config, t, sx, sy);
                let i = (((t/ATLAS_COLS)*CELL+cy)*width+(t%ATLAS_COLS)*CELL+cx)*4;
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
        alpha_mode: AlphaMode::Opaque,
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


#[cfg(test)]
mod atlas_tests{
    use super::*;
    #[test] fn all_ids_tiles_and_pages_are_consistent(){
        assert!(ATLAS_COLS*CELL<=2048 && ATLAS_ROWS*CELL<=2048);
        for id in 0..BLOCK_COUNT{
            let b=Block::from_u8(id as u8);
            assert_eq!(b as usize,id);
            for f in [Face::Side,Face::Top,Face::Bottom]{assert!(b.tile(f)<TILE_COUNT);}
        }
        let mut unique=std::collections::HashSet::new();
        for b in HOTBAR{assert!(unique.insert(b));assert!(b.is_placeable()||b.is_item());}
        for tile in 0..TILE_COUNT{
            let lo=tile_uv(tile,0.0,0.0);let hi=tile_uv(tile,1.0,1.0);
            assert!(lo[0]>0.0&&lo[1]>0.0&&hi[0]<1.0&&hi[1]<1.0&&lo[0]<hi[0]&&lo[1]<hi[1]);
        }
        assert!(!Block::from_u8(255).is_placeable());
        assert!(Block::Kelp.is_water()&&!Block::Kelp.is_solid());
    }
}
