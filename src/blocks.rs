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
pub const T_VENT_STONE: usize = 67;
pub const T_SINKWELL: usize = 68;
pub const T_SALVAGE_CACHE: usize = 69;
pub const T_REEF_SPEAR: usize = 70;
pub const T_WATER_JAR: usize = 71;
pub const T_FISH_JAR: usize = 72;
pub const T_SOUNDING_COMPASS: usize = 73;
pub const T_DIVE_FINS: usize = 74;
pub const T_PRESSURE_BRICK: usize = 75;
pub const T_POLISHED_SHELL: usize = 76;
pub const T_BOUGH: usize = 77;
pub const T_STONE_PICK: usize = 78;
pub const T_IRON_PICK: usize = 79;
pub const T_HATCHET: usize = 80;
pub const T_CUTLASS: usize = 81;
pub const T_IRON_INGOT: usize = 82;
pub const T_COPPER_INGOT: usize = 83;
pub const T_WORKBENCH: usize = 84;
pub const T_KILN: usize = 85;
pub const T_SEA_GLASS: usize = 86;
pub const T_COPPER_PLATE: usize = 87;
pub const T_GOLD_TILE: usize = 88;
pub const T_SHELL_MOSAIC: usize = 89;
pub const T_REED_PANEL: usize = 90;
pub const T_MOSS_BRICK: usize = 91;
pub const T_KELP_CAKE: usize = 92;
pub const T_CORAL_MOSAIC: usize = 93;
pub const T_SLATE_TILE: usize = 94;
pub const T_HOE: usize = 95;
pub const T_SEED_POUCH: usize = 96;
pub const T_GRAIN: usize = 97;
pub const T_FLATBREAD: usize = 98;
pub const T_SUPPLY_CRATE: usize = 99;
pub const T_CAMP_MAT: usize = 100;
pub const T_REED_VEST: usize = 101;
pub const T_IRON_VEST: usize = 102;
pub const T_HEARTH_TILE: usize = 103;
pub const T_TILLED_EARTH: usize = 104;
pub const T_CROP_SHOOT: usize = 105;
pub const T_CROP_YOUNG: usize = 106;
pub const T_CROP_RIPE: usize = 107;
pub const T_RAW_GAME:usize=108;
pub const T_ROAST:usize=109;
pub const T_HIDE:usize=110;
pub const T_BANDAGE:usize=111;
pub const T_BERRY_PRESERVE:usize=112;
pub const T_TRAIL_MARKER:usize=113;
pub const T_BEACON_STONE:usize=114;
pub const T_SILT_BRICK:usize=115;
pub const T_BASALT_TILE:usize=116;
pub const T_EMBERSTONE: usize = 117;
pub const T_CINDERBRICK: usize = 118;
pub const T_SOOT: usize = 119;
pub const T_CHARCOAL: usize = 120;
pub const T_FORGE_LAMP: usize = 121;
pub const T_ASH: usize = 122;
pub const T_SLAGGLASS: usize = 123;
pub const T_KILNCLAY: usize = 124;
pub const T_EMBER_CRYSTAL: usize = 125;
pub const T_CEDAR_LOG_SIDE: usize = 126;
pub const T_CEDAR_LOG_TOP: usize = 127;
pub const T_CEDAR_PLANKS: usize = 128;
pub const T_THATCH: usize = 129;
pub const T_WATTLE: usize = 130;
pub const T_HEDGE: usize = 131;
pub const T_BLOSSOM_HEDGE: usize = 132;
pub const T_FLAGSTONE: usize = 133;
pub const T_RUSHMAT: usize = 134;
pub const T_PEAT: usize = 135;
pub const T_INDIGO_TILE: usize = 136;
pub const T_SAFFRON_TILE: usize = 137;
pub const T_VERDANT_TILE: usize = 138;
pub const T_CRIMSON_TILE: usize = 139;
pub const T_IVORY_TILE: usize = 140;
pub const T_MOSAIC: usize = 141;
pub const T_BRASS: usize = 142;
pub const T_PEWTER: usize = 143;
pub const T_BEACON: usize = 144;
pub const TILE_COUNT: usize = 145;
pub const BLOCK_COUNT: usize = 151; // ids 116..=123 are world-only water states and are never selectable
pub const WORLD_BLOCK_COUNT:usize=151;
pub const PAGE_COUNT: usize = 15;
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
    VentStone = 66,
    Sinkwell = 67,
    SalvageCache = 68,
    ReefSpear = 69,
    WaterJar = 70,
    FishJar = 71,
    SoundingCompass = 72,
    DiveFins = 73,
    PressureBrick = 74,
    PolishedShell = 75,
    Bough = 76,
    StonePick = 77,
    IronPick = 78,
    Hatchet = 79,
    Cutlass = 80,
    IronIngot = 81,
    CopperIngot = 82,
    Workbench = 83,
    Kiln = 84,
    SeaGlass = 85,
    CopperPlate = 86,
    GoldTile = 87,
    ShellMosaic = 88,
    ReedPanel = 89,
    MossBrick = 90,
    KelpCake = 91,
    CoralMosaic = 92,
    SlateTile = 93,
    Hoe = 94,
    SeedPouch = 95,
    Grain = 96,
    Flatbread = 97,
    SupplyCrate = 98,
    CampMat = 99,
    ReedVest = 100,
    IronVest = 101,
    HearthTile = 102,
    TilledEarth = 103,
    CropShoot = 104,
    CropYoung = 105,
    CropRipe = 106,
    RawGame=107,
    Roast=108,
    Hide=109,
    Bandage=110,
    BerryPreserve=111,
    TrailMarker=112,
    BeaconStone=113,
    SiltBrick=114,
    BasaltTile=115,
    Flow1=116,Flow2=117,Flow3=118,Flow4=119,Flow5=120,Flow6=121,Flow7=122,FallingWater=123,
    Emberstone = 124,
    Cinderbrick = 125,
    Soot = 126,
    Charcoal = 127,
    ForgeLamp = 128,
    Ash = 129,
    Slagglass = 130,
    Kilnclay = 131,
    EmberCrystal = 132,
    CedarLog = 133,
    CedarPlanks = 134,
    Thatch = 135,
    Wattle = 136,
    Hedge = 137,
    BlossomHedge = 138,
    Flagstone = 139,
    Rushmat = 140,
    Peat = 141,
    IndigoTile = 142,
    SaffronTile = 143,
    VerdantTile = 144,
    CrimsonTile = 145,
    IvoryTile = 146,
    Mosaic = 147,
    Brass = 148,
    Pewter = 149,
    Beacon = 150,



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
    Block::VentStone,
    Block::Sinkwell,
    Block::ReefSpear,
    Block::WaterJar,
    Block::FishJar,
    Block::SoundingCompass,
    Block::DiveFins,
    Block::PressureBrick,
    Block::PolishedShell,
    Block::Bough,
    Block::StonePick,
    Block::IronPick,
    Block::Hatchet,
    Block::Cutlass,
    Block::IronIngot,
    Block::CopperIngot,
    Block::Workbench,
    Block::Kiln,
    Block::SeaGlass,
    Block::CopperPlate,
    Block::GoldTile,
    Block::ShellMosaic,
    Block::ReedPanel,
    Block::MossBrick,
    Block::KelpCake,
    Block::CoralMosaic,
    Block::SlateTile,
    Block::Hoe,
    Block::SeedPouch,
    Block::Grain,
    Block::Flatbread,
    Block::SupplyCrate,
    Block::CampMat,
    Block::ReedVest,
    Block::IronVest,
    Block::HearthTile,
    Block::RawGame,
    Block::Roast,
    Block::Hide,
    Block::Bandage,
    Block::BerryPreserve,
    Block::TrailMarker,
    Block::BeaconStone,
    Block::SiltBrick,
    Block::BasaltTile,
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
            66 => Block::VentStone,
            67 => Block::Sinkwell,
            68 => Block::SalvageCache,
            69 => Block::ReefSpear,
            70 => Block::WaterJar,
            71 => Block::FishJar,
            72 => Block::SoundingCompass,
            73 => Block::DiveFins,
            74 => Block::PressureBrick,
            75 => Block::PolishedShell,
            76 => Block::Bough,
            77 => Block::StonePick,
            78 => Block::IronPick,
            79 => Block::Hatchet,
            80 => Block::Cutlass,
            81 => Block::IronIngot,
            82 => Block::CopperIngot,
            83 => Block::Workbench,
            84 => Block::Kiln,
            85 => Block::SeaGlass,
            86 => Block::CopperPlate,
            87 => Block::GoldTile,
            88 => Block::ShellMosaic,
            89 => Block::ReedPanel,
            90 => Block::MossBrick,
            91 => Block::KelpCake,
            92 => Block::CoralMosaic,
            93 => Block::SlateTile,
            94 => Block::Hoe,
            95 => Block::SeedPouch,
            96 => Block::Grain,
            97 => Block::Flatbread,
            98 => Block::SupplyCrate,
            99 => Block::CampMat,
            100 => Block::ReedVest,
            101 => Block::IronVest,
            102 => Block::HearthTile,
            103 => Block::TilledEarth,
            104 => Block::CropShoot,
            105 => Block::CropYoung,
            106 => Block::CropRipe,
            107=>Block::RawGame,
            108=>Block::Roast,
            109=>Block::Hide,
            110=>Block::Bandage,
            111=>Block::BerryPreserve,
            112=>Block::TrailMarker,
            113=>Block::BeaconStone,
            114=>Block::SiltBrick,
            115=>Block::BasaltTile,



            116=>Block::Flow1,117=>Block::Flow2,118=>Block::Flow3,119=>Block::Flow4,120=>Block::Flow5,121=>Block::Flow6,122=>Block::Flow7,123=>Block::FallingWater,
            124 => Block::Emberstone,
            125 => Block::Cinderbrick,
            126 => Block::Soot,
            127 => Block::Charcoal,
            128 => Block::ForgeLamp,
            129 => Block::Ash,
            130 => Block::Slagglass,
            131 => Block::Kilnclay,
            132 => Block::EmberCrystal,
            133 => Block::CedarLog,
            134 => Block::CedarPlanks,
            135 => Block::Thatch,
            136 => Block::Wattle,
            137 => Block::Hedge,
            138 => Block::BlossomHedge,
            139 => Block::Flagstone,
            140 => Block::Rushmat,
            141 => Block::Peat,
            142 => Block::IndigoTile,
            143 => Block::SaffronTile,
            144 => Block::VerdantTile,
            145 => Block::CrimsonTile,
            146 => Block::IvoryTile,
            147 => Block::Mosaic,
            148 => Block::Brass,
            149 => Block::Pewter,
            150 => Block::Beacon,
            _ => Block::Air,
        }
    }

    /// Solid blocks stop the player and hide the faces behind them.
    pub fn is_solid(self) -> bool {
        !matches!(self, Block::Air) && !self.is_water() && !self.is_aquatic_plant() && !self.is_crop() && !self.is_item()
    }

    /// Waterlogged flora occupies water without obstructing swimming.
    pub fn is_aquatic_plant(self) -> bool { matches!(self, Self::Kelp | Self::Seagrass | Self::AmberCoral | Self::RoseCoral | Self::IndigoCoral | Self::Shell) }
    pub fn is_crop(self)->bool {matches!(self,Self::CropShoot|Self::CropYoung|Self::CropRipe)}
    pub fn is_water(self) -> bool { self.water_level().is_some() || self.is_aquatic_plant() }
    pub fn water_level(self)->Option<u8>{match self{Self::Water=>Some(0),Self::Flow1=>Some(1),Self::Flow2=>Some(2),Self::Flow3=>Some(3),Self::Flow4=>Some(4),Self::Flow5=>Some(5),Self::Flow6=>Some(6),Self::Flow7=>Some(7),Self::FallingWater=>Some(8),_=>None}}
    pub fn is_flow(self)->bool{self.water_level().is_some_and(|n|n>0)}
    pub fn from_water_level(n:u8)->Self {match n{0=>Self::Water,1..=8=>Self::from_u8(115+n),_=>Self::Air}}
    pub fn liquid_height(self)->f32{match self.water_level(){Some(1..=7)=>0.875-self.water_level().unwrap() as f32*0.10,Some(8)=>1.0,_=>0.875}}
    pub fn is_item(self) -> bool { matches!(self, Self::Pearl | Self::DiveMask | Self::Fish | Self::DriedFish | Self::Raft | Self::FishingRod | Self::SeaSalt | Self::ReefSpear | Self::WaterJar | Self::FishJar | Self::SoundingCompass | Self::DiveFins | Self::Bough | Self::StonePick | Self::IronPick | Self::Hatchet | Self::Cutlass | Self::IronIngot | Self::CopperIngot | Self::KelpCake | Self::Hoe | Self::SeedPouch | Self::Grain | Self::Flatbread | Self::ReedVest | Self::IronVest | Self::RawGame | Self::Roast | Self::Hide | Self::Bandage | Self::BerryPreserve) }
    pub fn is_placeable(self) -> bool { !self.is_item() && !self.is_flow() && !matches!(self,Self::Air|Self::Bedrock|Self::Water|Self::SalvageCache|Self::TilledEarth|Self::CropShoot|Self::CropYoung|Self::CropRipe) }
    pub fn is_luminous(self) -> bool { matches!(self,Self::Lantern|Self::SeaLamp|Self::BeaconStone|Self::ForgeLamp|Self::EmberCrystal|Self::Beacon) }

    pub fn is_breakable(self) -> bool {
        !matches!(self, Block::Air | Block::Water | Block::Bedrock) && !self.is_flow()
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
            Block::Water|Block::Flow1|Block::Flow2|Block::Flow3|Block::Flow4|Block::Flow5|Block::Flow6|Block::Flow7|Block::FallingWater => T_WATER,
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
            Block::VentStone => T_VENT_STONE,
            Block::Sinkwell => T_SINKWELL,
            Block::SalvageCache => T_SALVAGE_CACHE,
            Block::ReefSpear => T_REEF_SPEAR,
            Block::WaterJar => T_WATER_JAR,
            Block::FishJar => T_FISH_JAR,
            Block::SoundingCompass => T_SOUNDING_COMPASS,
            Block::DiveFins => T_DIVE_FINS,
            Block::PressureBrick => T_PRESSURE_BRICK,
            Block::PolishedShell => T_POLISHED_SHELL,
            Block::Bough => T_BOUGH,
            Block::StonePick => T_STONE_PICK,
            Block::IronPick => T_IRON_PICK,
            Block::Hatchet => T_HATCHET,
            Block::Cutlass => T_CUTLASS,
            Block::IronIngot => T_IRON_INGOT,
            Block::CopperIngot => T_COPPER_INGOT,
            Block::Workbench => T_WORKBENCH,
            Block::Kiln => T_KILN,
            Block::SeaGlass => T_SEA_GLASS,
            Block::CopperPlate => T_COPPER_PLATE,
            Block::GoldTile => T_GOLD_TILE,
            Block::ShellMosaic => T_SHELL_MOSAIC,
            Block::ReedPanel => T_REED_PANEL,
            Block::MossBrick => T_MOSS_BRICK,
            Block::KelpCake => T_KELP_CAKE,
            Block::CoralMosaic => T_CORAL_MOSAIC,
            Block::SlateTile => T_SLATE_TILE,
            Block::Hoe => T_HOE,
            Block::SeedPouch => T_SEED_POUCH,
            Block::Grain => T_GRAIN,
            Block::Flatbread => T_FLATBREAD,
            Block::SupplyCrate => T_SUPPLY_CRATE,
            Block::CampMat => T_CAMP_MAT,
            Block::ReedVest => T_REED_VEST,
            Block::IronVest => T_IRON_VEST,
            Block::HearthTile => T_HEARTH_TILE,
            Block::TilledEarth => T_TILLED_EARTH,
            Block::CropShoot => T_CROP_SHOOT,
            Block::CropYoung => T_CROP_YOUNG,
            Block::CropRipe => T_CROP_RIPE,
            Block::RawGame=>T_RAW_GAME,
            Block::Roast=>T_ROAST,
            Block::Hide=>T_HIDE,
            Block::Bandage=>T_BANDAGE,
            Block::BerryPreserve=>T_BERRY_PRESERVE,
            Block::TrailMarker=>T_TRAIL_MARKER,
            Block::BeaconStone=>T_BEACON_STONE,
            Block::SiltBrick=>T_SILT_BRICK,
            Block::BasaltTile=>T_BASALT_TILE,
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
            Block::Water => "Water source",
            Block::Flow1|Block::Flow2|Block::Flow3|Block::Flow4|Block::Flow5|Block::Flow6|Block::Flow7|Block::FallingWater=>"Flowing water",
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
            Block::VentStone => "Upwelling Vent",
            Block::Sinkwell => "Sinkwell",
            Block::SalvageCache => "Sealed Salvage Cache",
            Block::ReefSpear => "Tethered Reef Spear",
            Block::WaterJar => "Water Jar",
            Block::FishJar => "Silverfin Jar",
            Block::SoundingCompass => "Sounding Compass",
            Block::DiveFins => "Dive Fins",
            Block::PressureBrick => "Pressure Brick",
            Block::PolishedShell => "Polished Shell",
            Block::Bough => "Wooden Handle",
            Block::StonePick => "Stone Pick",
            Block::IronPick => "Iron Pick",
            Block::Hatchet => "Copper Hatchet",
            Block::Cutlass => "Iron Cutlass",
            Block::IronIngot => "Iron Ingot",
            Block::CopperIngot => "Copper Ingot",
            Block::Workbench => "Crafting Bench",
            Block::Kiln => "Field Kiln",
            Block::SeaGlass => "Sea Glass",
            Block::CopperPlate => "Copper Plate",
            Block::GoldTile => "Gold Tile",
            Block::ShellMosaic => "Shell Mosaic",
            Block::ReedPanel => "Reed Panel",
            Block::MossBrick => "Moss Brick",
            Block::KelpCake => "Kelp Cake",
            Block::CoralMosaic => "Coral Mosaic",
            Block::SlateTile => "Slate Tile",
            Block::Hoe => "Cultivator",
            Block::SeedPouch => "Sungrain Seeds",
            Block::Grain => "Sungrain",
            Block::Flatbread => "Sungrain Flatbread",
            Block::SupplyCrate => "Supply Crate",
            Block::CampMat => "Camp Mat",
            Block::ReedVest => "Reed Vest",
            Block::IronVest => "Iron Vest",
            Block::HearthTile => "Hearth Tile",
            Block::TilledEarth => "Tilled Earth",
            Block::CropShoot => "Sungrain Shoot",
            Block::CropYoung => "Young Sungrain",
            Block::CropRipe => "Ripe Sungrain",
            Block::RawGame=>"Fresh Game",
            Block::Roast=>"Camp Roast",
            Block::Hide=>"Speckled Hide",
            Block::Bandage=>"Field Wrap",
            Block::BerryPreserve=>"Berry Preserve",
            Block::TrailMarker=>"Trail Marker",
            Block::BeaconStone=>"Beacon Stone",
            Block::SiltBrick=>"Silt Brick",
            Block::BasaltTile=>"Basalt Tile",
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

fn texture_pixel(config: &crate::launch::LaunchConfig, tile:usize, x:i32, y:i32)->[u8;4] {
    if let Some(rgb)=config.textures.get(&tile) {
        let i=(y as usize*TILE_PX+x as usize)*3;
        if i+2<rgb.len() {return [rgb[i],rgb[i+1],rgb[i+2],255];}
    }
    let mut p=crate::texture_art::pixel(tile,x,y);
    if config.palette==1 && matches!(tile,T_GRASS_TOP|T_GRASS_SIDE|T_LEAVES|T_BIRCH_LEAVES|T_MOSS) {
        // Original autumn palette, blend rather than overexpose.
        p[0]=((p[0] as u16*2+175)/3) as u8;
        p[1]=((p[1] as u16*2+107)/3) as u8;
    } else if config.palette==2 && matches!(tile,T_STONE|T_COBBLE|T_SLATE|T_SAND|T_SANDSTONE|T_SAND_BRICKS) {
        p[0]=((p[0] as u16*2+123)/3) as u8;
        p[1]=((p[1] as u16*2+175)/3) as u8;
        p[2]=((p[2] as u16*2+192)/3) as u8;
    }
    if config.palette==3 && matches!(tile,T_REEF_STONE|T_REEF_BRICK|T_KELP|T_SEAGRASS|T_SAND|T_SHELL_TILE) {
        p[0]=((p[0] as u16*3+142)/4) as u8;p[1]=((p[1] as u16*3+190)/4) as u8;p[2]=((p[2] as u16*3+171)/4) as u8;
    }else if config.palette==4 && matches!(tile,T_GRASS_TOP|T_GRASS_SIDE|T_LEAVES|T_BIRCH_LEAVES|T_MOSS|T_STONE) {
        p[0]=((p[0] as u16*3+115)/4) as u8;p[1]=((p[1] as u16*3+151)/4) as u8;p[2]=((p[2] as u16*3+157)/4) as u8;
    }
    p
}

const HUD_TILE: usize=40;
const HUD_GAP: usize=4;
/// Samples the three visible faces of an orthographic cube. The transparent 
/// exterior is represented by None, so even a solid-color resource pack is correct.
fn cube_pixel(config:&crate::launch::LaunchConfig,b:Block,fx:f32,fy:f32)->Option<[u8;4]>{
    let ax=(fx-20.0)/15.0;let ay=(fy-4.0)/7.5;
    let (u,v)=((ay+ax)*0.5,(ay-ax)*0.5);
    let sample=|face:Face,u:f32,v:f32,shade:f32| {
        let mut c=texture_pixel(config,b.tile(face),(u*16.).floor().clamp(0.,15.) as i32,(v*16.).floor().clamp(0.,15.) as i32);
        for k in 0..3{c[k]=(c[k] as f32*shade).round() as u8;}c
    };
    if (0.0..1.0).contains(&u)&&(0.0..1.0).contains(&v){return Some(sample(Face::Top,u,v,1.0))}
    let side_y=fy-(11.5+(1.-ax.abs())*7.5);
    if ax.abs()<1.0&&(0.0..15.0).contains(&side_y) {
        return Some(sample(Face::Side,if ax<0.{1.+ax}else{ax},side_y/15.,if ax<0.{0.80}else{0.63}))
    }
    None
}
fn hud_pixel(config:&crate::launch::LaunchConfig,b:Block,x:usize,y:usize)->[u8;4]{
    let n=HUD_TILE;
    if x==0||y==0||x==n-1||y==n-1{return [105,117,112,255]}
    if x==1||y==1||x==n-2||y==n-2{return [37,47,44,255]}
    let bg=[46,53,47,255];
    if b==Block::Air{return bg;}
    if b.is_item() {
        if (7..33).contains(&x)&&(6..32).contains(&y){
            let tile=b.tile(Face::Side);
            let c=texture_pixel(config,tile,((x-7)*16/26) as i32,((y-6)*16/26) as i32);
            return if config.textures.contains_key(&tile)||c!=[28,39,44,255]{c}else{bg};
        }
        return bg;
    }
    cube_pixel(config,b,x as f32+0.5,y as f32+0.5).unwrap_or(bg)
}

const HAND_SIZE:usize=64;
/// Original screen-space arm with a charcoal-blue sleeve and copper glove.
/// The held cube/item is rendered into the very same immutable image. No
/// extra 3D depth attachment, material updates, or animated camera motion.
fn hand_pixel(config:&crate::launch::LaunchConfig,held:Option<Block>,x:usize,y:usize)->[u8;4]{
    let fx=x as f32+0.5;let fy=y as f32+0.5;
    let mut p=[0,0,0,0];
    // Projected forearm from bottom-right to center-left. Two shaded planes
    // and a cuff make a readable, blocky first-person character silhouette.
    let u=(fx+fy-69.0)/56.0;let v=(fx-fy+12.0)/24.0;
    if (0.0..1.15).contains(&u)&&(-0.55..0.55).contains(&v){
        let glove=u<0.39;let cuff=(0.39..0.49).contains(&u);
        let light=v<0.14;
        let detail=((x/3+y/4)%3) as u8;
        p=if glove {if light{[163+detail*4,117+detail*3,78,255]}else{[109,76,52,255]}}
          else if cuff{if light{[113,126,117,255]}else{[69,82,75,255]}}
          else if light{[58+detail*3,91+detail*3,109+detail*2,255]}
          else{[39,61,77,255]};
    }
    if let Some(b)=held {
        if b.is_item(){
            // The original item art has an explicit dark background. Keep
            // custom textures intact even if a pack uses that same color.
            if (4..42).contains(&x)&&(2..40).contains(&y){
                let tile=b.tile(Face::Side);
                let c=texture_pixel(config,tile,((x-4)*16/38) as i32,((y-2)*16/38) as i32);
                if config.textures.contains_key(&tile)||c!=[28,39,44,255]{return c;}
            }
        }else if let Some(c)=cube_pixel(config,b,(fx-1.0)/1.35,fy/1.35){
            return c;
        }
    }
    p
}

#[derive(Resource)]
pub struct Atlas {
    pub image: Handle<Image>,
    pub hud_pages: Vec<Handle<Image>>,
    pub hands:Vec<Handle<Image>>,
    pub icons:Vec<Handle<Image>>,
    pub empty_hand:Handle<Image>,
    pub solid: Handle<StandardMaterial>,
    pub water: Handle<StandardMaterial>,
    
}

fn make_image(data:Vec<u8>,width:usize,height:usize,mips:u32,sampler:ImageSampler)->Image{
    let mut image=Image::default();image.data=data;
    image.texture_descriptor.size=Extent3d{width:width as u32,height:height as u32,depth_or_array_layers:1};
    image.texture_descriptor.format=TextureFormat::Rgba8UnormSrgb;
    image.texture_descriptor.mip_level_count=mips;image.sampler=sampler;image
}
pub fn compose_hotbar(config:&crate::launch::LaunchConfig,slots:[Block;9])->Image{
    let (w,h)=(9*HUD_TILE+8*HUD_GAP,HUD_TILE);
    let mut pixels=vec![0u8;w*h*4];
    for (slot,block) in slots.into_iter().enumerate(){for y in 0..HUD_TILE{for x in 0..HUD_TILE{
        let p=hud_pixel(config,block,x,y);
        let i=(y*w+slot*(HUD_TILE+HUD_GAP)+x)*4;pixels[i..i+4].copy_from_slice(&p);
    }}}
    make_image(pixels,w,h,1,ImageSampler::nearest())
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
    // One immutable strip for the initial UI, plus precomputed item images.
    let hud_pages=vec![images.add(compose_hotbar(&config,[Block::Air;9]))];
    let mut icons=Vec::with_capacity(BLOCK_COUNT);
    let mut hands=Vec::with_capacity(BLOCK_COUNT);
    for id in 0..BLOCK_COUNT{
        let b=Block::from_u8(id as u8);
        let mut pixels=Vec::with_capacity(HUD_TILE*HUD_TILE*4);
        for y in 0..HUD_TILE{for x in 0..HUD_TILE{pixels.extend_from_slice(&hud_pixel(&config,b,x,y));}}
        icons.push(images.add(make_image(pixels,HUD_TILE,HUD_TILE,1,ImageSampler::nearest())));
        let mut pixels=Vec::with_capacity(HAND_SIZE*HAND_SIZE*4);
        for y in 0..HAND_SIZE{for x in 0..HAND_SIZE{pixels.extend_from_slice(&hand_pixel(&config,(b!=Block::Air).then_some(b),x,y));}}
        hands.push(images.add(make_image(pixels,HAND_SIZE,HAND_SIZE,1,ImageSampler::nearest())));
    }
    let empty_hand=hands[0].clone();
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
    // Pixel-sharp magnification, filtered minification. Eight texel borders protect nearby tiles.
    image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        mag_filter: ImageFilterMode::Nearest,
        min_filter: ImageFilterMode::Linear,
        mipmap_filter: ImageFilterMode::Linear,
        ..default()
    });
    let image = images.add(image);

    // Unlit: all shading (face direction, ambient occlusion, skylight) is baked into vertex colours
    // with stable immutable materials; atmosphere and fog carry the day/night transition.
    let solid = materials.add(StandardMaterial {
        base_color_texture: Some(image.clone()),
        unlit: true,
        ..default()
    });
    // The water mesh has its own repeatable texture and static opaque depth-writing material.
    // No overlapping transparent passes, wave animation, or per-frame material edits.
    let mut water_base=Vec::with_capacity(TILE_PX*TILE_PX*4);
    for y in 0..TILE_PX{for x in 0..TILE_PX{
        water_base.extend_from_slice(&texture_pixel(&config,T_WATER,x as i32,y as i32));
    }}
    let mut water_data=water_base.clone();let mut level=water_base;let mut dim=TILE_PX;
    for _ in 1..5{
        let n=dim/2;let mut out=vec![0u8;n*n*4];
        for y in 0..n{for x in 0..n{for ch in 0..4{
            let mut v=0u32;for dy in 0..2{for dx in 0..2{v+=level[((y*2+dy)*dim+x*2+dx)*4+ch] as u32;}}
            out[(y*n+x)*4+ch]=(v/4) as u8;
        }}}
        water_data.extend_from_slice(&out);level=out;dim=n;
    }
    let water_texture=images.add(make_image(water_data,TILE_PX,TILE_PX,5,
        ImageSampler::Descriptor(ImageSamplerDescriptor{
            address_mode_u:bevy::image::ImageAddressMode::Repeat,
            address_mode_v:bevy::image::ImageAddressMode::Repeat,
            mag_filter:ImageFilterMode::Linear,min_filter:ImageFilterMode::Linear,
            mipmap_filter:ImageFilterMode::Linear,..default()
        })));
    let water = materials.add(StandardMaterial {
        base_color_texture:Some(water_texture),
        base_color:Color::srgba(0.88,0.97,1.0,0.70),
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        ..default()
    });
    commands.insert_resource(Atlas { image, hud_pages, hands, icons, empty_hand, solid, water });
}


#[cfg(test)]
mod atlas_tests{
    use super::*;
    #[test] fn original_texture_set_is_opaque_distinct_and_varied(){
        use std::collections::HashSet;
        let mut patterns=HashSet::new();
        for id in 0..TILE_COUNT {
            let pixels:Vec<_>=(0..16).flat_map(|y|(0..16).map(move |x|crate::texture_art::pixel(id,x,y))).collect();
            assert!(pixels.iter().all(|p|p[3]==255),"tile {id} alpha");
            let unique:HashSet<_>=pixels.iter().copied().collect();
            assert!(unique.len()>=3,"tile {id} lacks detail");
            assert!(patterns.insert(pixels),"tile {id} duplicates another");
        }
        for x in -16..32{for y in -16..32{
            assert_eq!(crate::texture_art::water_pixel(x,y),crate::texture_art::water_pixel(x+16,y+16));
        }}
    }
    #[test] fn inventory_cubes_are_distinct_with_opaque_shaded_faces(){
        let c=crate::launch::LaunchConfig::default();
        let icons:std::collections::HashSet<_>=HOTBAR.iter().map(|&b| {
            let mut pixels=Vec::new();
            for y in 0..HUD_TILE {for x in 0..HUD_TILE {
                let p=hud_pixel(&c,b,x,y);assert_eq!(p[3],255);pixels.push(p);
            }}
            pixels
        }).collect();
        assert_eq!(icons.len(),HOTBAR.len());
        let grass=hud_pixel(&c,Block::Grass,20,12);
        assert!(grass[1]>grass[0]&&grass[1]>grass[2]);
        assert_ne!(hud_pixel(&c,Block::Stone,10,20),hud_pixel(&c,Block::Stone,30,20));
    }
    #[test] fn viewmodel_has_transparent_exterior_and_visible_arm(){
        let c=crate::launch::LaunchConfig::default();
        let mut empty=0;let mut occupied=0;let mut changed=0;
        for y in 0..HAND_SIZE {for x in 0..HAND_SIZE {
            let a=hand_pixel(&c,None,x,y);let b=hand_pixel(&c,Some(Block::Grass),x,y);
            assert!(matches!(a[3],0|255)&&matches!(b[3],0|255));
            if a[3]==0{empty+=1}else{occupied+=1}
            if a!=b{changed+=1;}
        }}
        assert!(empty>1000&&occupied>300&&changed>300);
    }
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
