//! Infinite voxel world: terrain generation, async chunk streaming, meshing, raycasting.

use std::collections::{HashMap, HashSet, VecDeque};

use bevy::asset::RenderAssetUsages;
use bevy::prelude::*;
use bevy::render::mesh::{Indices, PrimitiveTopology};
use bevy::tasks::{block_on, futures_lite::future, AsyncComputeTaskPool, Task};
use noise::{NoiseFn, OpenSimplex};

use crate::blocks::{hash2, tile_uv, Atlas, Block, Face};
use crate::player::Player;

pub const CS: i32 = 16;
pub const HEIGHT: i32 = 64;
pub const SEA: i32 = 22; // legacy editions
pub const EXPANSE_HEIGHT:i32=192;
pub const EXPANSE_SEA:i32=58;
pub const DEEPWATER_HEIGHT:i32=224;
pub const DEEPWATER_SEA:i32=82;
pub const fn height_limit(generator:u8)->i32 {if generator>=7{DEEPWATER_HEIGHT}else if generator>=5{EXPANSE_HEIGHT}else{HEIGHT}}
pub const fn sea_level(generator:u8)->i32 {if generator>=8{130}else if generator>=7{DEEPWATER_SEA}else if generator>=5{EXPANSE_SEA}else{SEA}}
#[cfg(target_os = "android")]
pub const MAX_RENDER_DIST: i32 = 6;
#[cfg(not(target_os = "android"))]
pub const MAX_RENDER_DIST: i32 = 8;
#[cfg(target_os = "android")]
pub const START_RENDER_DIST: i32 = 4;
#[cfg(not(target_os = "android"))]
pub const START_RENDER_DIST: i32 = 6;
const MIN_RENDER_DIST: i32 = 2;
const MAX_GEN_INFLIGHT: usize = 4;
const MAX_MESH_INFLIGHT: usize = 4;
const MAX_APPLY_PER_FRAME: usize = 1;

fn idx(x: i32, y: i32, z: i32) -> usize {
    ((y * CS + z) * CS + x) as usize
}

#[derive(Resource)]
pub struct RenderDist(pub i32);

#[derive(Resource)]
pub struct VoxelWorld {
    pub seed: u32,
    pub generator: u8,
    noise: OpenSimplex,
    pub chunks: HashMap<IVec2, Vec<Block>>,
    pub edits: HashMap<IVec2, HashMap<IVec3, Block>>,
    pub storage: HashMap<IVec3, Vec<(u8,u16)>>,
    pub camp: Option<IVec3>,
    fluid_queue:VecDeque<IVec3>,
    fluid_pending:HashSet<IVec3>,
}

#[derive(Resource, Default)]
pub struct DirtyChunks(pub HashSet<IVec2>);

#[derive(Resource, Default)]
pub struct LoadedChunks(pub HashMap<IVec2, Vec<Entity>>);

type MeshPair = (Option<Mesh>, Option<Mesh>);

#[derive(Resource, Default)]
pub struct Streaming {
    gen: HashMap<IVec2, Task<Vec<Block>>>,
    mesh: HashMap<IVec2, Task<MeshPair>>,
}

pub fn chunk_of(p: IVec3) -> IVec2 {
    IVec2::new(p.x.div_euclid(CS), p.z.div_euclid(CS))
}

// ---------------------------------------------------------------- terrain

#[derive(Clone, Copy, PartialEq)]
enum Biome { Plains, Forest, Desert, Ocean, Taiga, Alpine, Wetlands, Badlands, Highlands, Reef, KelpForest, Abyss, PolarSea, SandShelf, Lagoon, IslandCoast, River, Redwood, Steppe, TwilightShelf, VentField }
impl Biome {
    fn name(self)->&'static str {match self {Self::Plains=>"Plains",Self::Forest=>"Birch woodland",Self::Desert=>"Desert",Self::Ocean=>"Ocean",Self::Taiga=>"Pine taiga",Self::Alpine=>"Alpine",Self::Wetlands=>"Wetlands",Self::Badlands=>"Badlands",Self::Highlands=>"Highlands",Self::Reef=>"Sunlit reef",Self::KelpForest=>"Kelp forest",Self::Abyss=>"Deep trench",Self::PolarSea=>"Cold sea",Self::SandShelf=>"Sand shelf",Self::Lagoon=>"Blue lagoon",Self::IslandCoast=>"Island coast",Self::River=>"River valley",Self::Redwood=>"Tall woodland",Self::Steppe=>"Golden steppe",Self::TwilightShelf=>"Twilight shelf",Self::VentField=>"Hydrothermal field"}}
}
fn continental(noise:&OpenSimplex,x:i32,z:i32)->f64 {
    noise.get([x as f64*0.0021+83.0,z as f64*0.0021-97.0])
}
fn modern_biome(noise:&OpenSimplex,x:i32,z:i32,h:i32)->Biome {
    let temp=noise.get([x as f64*0.0032+300.0,z as f64*0.0032+300.0]);
    let moisture=noise.get([x as f64*0.004-700.0,z as f64*0.004+120.0]);
    let c=continental(noise,x,z);
    if c< -0.25 {Biome::Ocean}
    else if h>=45 {Biome::Alpine}
    else if temp< -0.29 {Biome::Taiga}
    else if temp>0.35 && moisture< -0.17 {Biome::Badlands}
    else if temp>0.31 {Biome::Desert}
    else if moisture>0.39 && h<SEA+8 {Biome::Wetlands}
    else if h>=36 {Biome::Highlands}
    else if moisture>0.13 {Biome::Forest}
    else {Biome::Plains}
}
/// Expanse's continuous continental, relief and river fields. New worlds only.
fn expanse_fields(n:&OpenSimplex,x:i32,z:i32)->(f64,f64,f64) {
    let (x,z)=(x as f64,z as f64);
    let c=n.get([x*0.0019+83.,z*0.0019-97.]);
    let relief=n.get([x*0.0057-231.,z*0.0057+397.]);
    let river=n.get([x*0.0042+211.,z*0.0042-341.]).abs();
    (c,relief,river)
}
fn expanse_height(n:&OpenSimplex,x:i32,z:i32)->i32{
    let (c,relief,river)=expanse_fields(n,x,z);
    let (xf,zf)=(x as f64,z as f64);
    let smooth=|t:f64|{let t=t.clamp(0.,1.);t*t*(3.-2.*t)};
    let land=smooth((c+0.30)/0.35);
    let detail=n.get([xf*0.032,zf*0.032])*3.;
    let trench=n.get([xf*0.008-31.,zf*0.008+62.]);
    let seabed=28.+c*34.+trench*12.+detail;
    let mountains=relief.max(0.).powi(2)*114.+c.max(0.).powi(2)*65.;
    let terrain=65.+relief*14.+mountains+detail;
    let base=seabed+(terrain-seabed)*land;
    // Meandering channels join the sea. Smooth banks do not form vertical walls.
    let carve=(1.-smooth((river-0.018)/0.09))*smooth((c+0.14)/0.28);
    let h=base+(55.+detail*0.25-base)*carve;
    h.round().clamp(4.,(EXPANSE_HEIGHT-16) as f64) as i32
}
fn expanse_biome(n:&OpenSimplex,x:i32,z:i32,h:i32)->Biome{
    let (c,_,river)=expanse_fields(n,x,z);
    let temp=n.get([x as f64*0.0028+300.,z as f64*0.0028+300.]);
    let wet=n.get([x as f64*0.0038-700.,z as f64*0.0038+120.]);
    let habitat=n.get([x as f64*0.012+117.,z as f64*0.012-31.]);
    let depth=EXPANSE_SEA-h;
    if c>0.0&&river<0.045&&h<=EXPANSE_SEA+1{Biome::River}
    else if depth>0{
        if depth>=37{Biome::Abyss}
        else if temp< -0.28{Biome::PolarSea}
        else if depth<=6&&temp>0.1{Biome::Lagoon}
        else if depth<=17&&temp> -0.04&&habitat> -0.18{Biome::Reef}
        else if habitat> -0.05&&depth>=5{Biome::KelpForest}
        else{Biome::SandShelf}
    }else if h>=112{Biome::Alpine}
    else if h>=91{Biome::Highlands}
    else if h<=EXPANSE_SEA+3{Biome::IslandCoast}
    else if temp< -0.26{Biome::Taiga}
    else if temp>0.31&&wet< -0.16{Biome::Badlands}
    else if temp>0.30{Biome::Desert}
    else if wet>0.43&&h<EXPANSE_SEA+12{Biome::Wetlands}
    else if wet>0.27{Biome::Redwood}
    else if wet>0.07{Biome::Forest}
    else if wet< -0.19{Biome::Steppe}
    else{Biome::Plains}
}
fn expanse_cave(n:&OpenSimplex,x:i32,y:i32,z:i32,h:i32)->bool{
    if y<4||y>h-1{return false}
    let (x,yf,z)=(x as f64,y as f64,z as f64);
    // Intersect two continuous 3-D fields for connected winding tunnels.
    let a=n.get([x*0.028,yf*0.038,z*0.028]);
    let b=n.get([x*0.036+71.,yf*0.031-124.,z*0.036+50.]);
    let chambers=n.get([x*0.023-211.,yf*0.035+130.,z*0.023+13.]);
    let deep=y<h-5;
    (deep&&a.abs()<0.085&&b.abs()<0.11)
        ||(deep&&chambers>0.57)
        // Rare near-surface openings in hills; water below sea fills submerged caves.
        ||(h>EXPANSE_SEA+5&&y>=h-5&&a.abs()<0.05&&b.abs()<0.07)
}
fn world_height(noise:&OpenSimplex,x:i32,z:i32,generator:u8)->i32 {
    if generator>=7{
        let old=expanse_height(noise,x,z) as f64;
        let (c,_,_)=expanse_fields(noise,x,z);
        let smooth=|t:f64|{let t=t.clamp(0.,1.);t*t*(3.-2.*t)};
        let weight=smooth((EXPANSE_SEA as f64-old-5.)/20.)*smooth((-c+0.12)/0.32);
        let trench=noise.get([x as f64*0.008-61.,z as f64*0.008+24.]);
        if generator>=8 {
            // Keep six blocks of coastal shelf. Expand the continental slope and
            // cut channels along the low-frequency fault field farther out.
            let shelf=smooth((EXPANSE_SEA as f64-old-6.)/19.);
            let fault=1.-smooth(trench.abs()/0.32);
            let drop=shelf*(54.+22.*fault)+weight*(28.+trench*12.);
            return (old+72.-drop).round().clamp(3.,208.) as i32;
        }
        return (old+24.-weight*(30.+trench*18.)).round().clamp(3.,(DEEPWATER_HEIGHT-16) as f64) as i32;
    }
    if generator>=5{return expanse_height(noise,x,z);}
    if generator==0 {return column_height(noise,x,z);}
    let c=continental(noise,x,z);
    let detail=noise.get([x as f64*0.031,z as f64*0.031])*3.0;
    let hills=noise.get([x as f64*0.009+14.0,z as f64*0.009-51.0]);
    // Broad connected ocean basins and continental shelves, not just disconnected lakes.
    let land=((c+0.25)/0.35).clamp(0.0,1.0);
    let smooth=land*land*(3.0-2.0*land);
    let seabed=12.0+c*9.0+detail;
    let terrain=25.0+hills*8.0+detail+c.max(0.0)*22.0;
    let h=seabed+(terrain-seabed)*smooth;
    // Generator 2 alone gains shelves, troughs and deeper basins. Existing terrain stays exact.
    let ocean_detail=if generator>=2 && h<(SEA-2) as f64 {
        let basin=noise.get([x as f64*0.006+41.0,z as f64*0.006-19.0]);
        let shelf=noise.get([x as f64*0.018+12.0,z as f64*0.018+67.0]);
        let weight=((SEA as f64-2.0-h)/5.0).clamp(0.0,1.0);
        (basin*6.0+shelf*2.5-2.0)*weight
    }else{0.0};
    // New edition only: island chains and shallow lagoons between continents.
    // Classic through Depths retain their exact historical heights.
    let island=if generator>=4 {
        let ridge=noise.get([x as f64*0.013+460.0,z as f64*0.013-123.0]);
        let chain=noise.get([x as f64*0.004-193.0,z as f64*0.004+62.0]);
        if c< -0.08 && chain> -0.22 { ((ridge-0.10)*35.0).clamp(0.0,18.0) }else{0.0}
    }else{0.0};
    (h+ocean_detail+island).round().clamp(4.0,(HEIGHT-10) as f64) as i32
}
fn world_biome(noise:&OpenSimplex,x:i32,z:i32,h:i32,generator:u8)->Biome {
    if generator>=7{
        let depth=sea_level(generator)-h;
        if depth>=42{
            let habitat=noise.get([x as f64*0.015-163.,z as f64*0.015+209.]);
            return if habitat>0.16{Biome::VentField}else if depth>=64{Biome::Abyss}else{Biome::TwilightShelf};
        }
        return expanse_biome(noise,x,z,h-sea_level(generator)+EXPANSE_SEA);
    }
    if generator>=5{return expanse_biome(noise,x,z,h);}
    if generator>=2 && h<SEA {
        let temp=noise.get([x as f64*0.0032+300.0,z as f64*0.0032+300.0]);
        let habitat=noise.get([x as f64*0.011+117.0,z as f64*0.011-31.0]);
        if generator>=4 && h>=SEA-5 && h<SEA && temp> -0.20 {Biome::Lagoon}
        else if h<=7 {Biome::Abyss}
        else if temp< -0.30 {Biome::PolarSea}
        else if h>=SEA-9 && temp>0.02 && habitat> -0.17 {Biome::Reef}
        else if h<SEA-3 && habitat> -0.10 {Biome::KelpForest}
        else {Biome::SandShelf}
    } else if generator>=4 && h<=SEA+3 && continental(noise,x,z)< -0.08 {Biome::IslandCoast} else if generator==0 {biome_at(noise,x,z)} else {modern_biome(noise,x,z,h)}
}

fn biome_at(noise: &OpenSimplex, wx: i32, wz: i32) -> Biome {
    let t = noise.get([wx as f64 * 0.004 + 300.0, wz as f64 * 0.004 + 300.0]);
    let f = noise.get([wx as f64 * 0.006 - 700.0, wz as f64 * 0.006 + 120.0]);
    if t > 0.45 {
        Biome::Desert
    } else if f > 0.25 {
        Biome::Forest
    } else {
        Biome::Plains
    }
}

pub fn column_height(noise: &OpenSimplex, wx: i32, wz: i32) -> i32 {
    let x = wx as f64;
    let z = wz as f64;
    let n1 = noise.get([x * 0.008, z * 0.008]);
    let n2 = noise.get([x * 0.03, z * 0.03]);
    let n3 = noise.get([x * 0.11, z * 0.11]);
    let m = noise.get([x * 0.012 + 100.0, z * 0.012 - 50.0]).max(0.0);
    let h = 24.0 + n1 * 10.0 + n2 * 5.0 + n3 * 1.5 + m * m * 20.0;
    (h.round() as i32).clamp(2, HEIGHT - 10)
}

fn tree_at(noise: &OpenSimplex, wx: i32, wz: i32, h: i32) -> Option<i32> {
    if h <= SEA + 1 || h >= 42 {
        return None;
    }
    let chance = match biome_at(noise, wx, wz) {
        Biome::Desert => return None,
        Biome::Forest => 0.035,
        Biome::Plains => 0.007,
        _=>0.0,
    };
    if hash2(wx, wz, 77) < chance {
        Some(4 + (hash2(wx, wz, 78) * 3.0) as i32)
    } else {
        None
    }
}

pub fn generate_chunk(
    seed: u32,
    c: IVec2,
    edits: Option<HashMap<IVec3, Block>>,
    generator: u8,
) -> Vec<Block> {
    let noise = OpenSimplex::new(seed);
    let height=height_limit(generator);let sea=sea_level(generator);
    let mut blocks = vec![Block::Air; (CS * height * CS) as usize];
    let ox = c.x * CS;
    let oz = c.y * CS;
    for z in 0..CS {
        for x in 0..CS {
            let wx = ox + x;
            let wz = oz + z;
            let h = world_height(&noise, wx, wz,generator);
            let biome=world_biome(&noise,wx,wz,h,generator);
            let desert = biome == Biome::Desert;
            let sandy = h <= sea + 1 || desert || biome==Biome::Ocean;
            let badlands=biome==Biome::Badlands;
            for y in 0..=h.max(sea) {
                let mut b = if y == 0 {
                    Block::Bedrock
                } else if y > h {
                    Block::Water
                } else if y == h {
                    if generator>0 && biome==Biome::Taiga && h>sea+1 {Block::PackedSnow}
                    else if generator>0 && biome==Biome::Alpine {Block::Snow}
                    else if badlands {Block::Terracotta}
                    else if generator>0 && biome==Biome::Wetlands && h>sea {Block::Moss}
                    else if sandy {
                        if generator>0 && h<sea-4 && hash2(wx,wz,921)>0.52 {Block::Gravel} else {Block::Sand}
                    } else if h >= (if generator>=8{184}else if generator>=7{136}else if generator>=5{112}else{46}) {
                        Block::Snow
                    } else {
                        Block::Grass
                    }
                } else if y >= h - 3 {
                    if badlands {Block::Terracotta}
                    else if generator>0 && biome==Biome::Alpine {Block::Granite}
                    else if generator>0 && biome==Biome::Wetlands && hash2(wx,wz,922)<0.20 {Block::Clay}
                    else if sandy {
                        Block::Sand
                    } else {
                        Block::Dirt
                    }
                } else if sandy && y >= h - 7 {
                    Block::Sandstone
                } else if generator>0 && y<(if generator>=5{22}else{13}) && hash2(wx^(y<<9),wz,931)<0.006 {Block::Crystal}
                else if generator>0 && y<(if generator>=5{38}else{25}) && hash2(wx^(y<<9),wz,932)<0.006 {Block::Gold}
                else if generator>0 && y<(if generator>=5{70}else{34}) && hash2(wx^(y<<9),wz,933)<0.009 {Block::Quartz}
                else if generator>0 && y<12 && hash2(wx/3,wz/3,934)<0.30 {Block::Basalt}
                else if generator>0 && y<40 && hash2(wx/3,wz/3,935)<0.12 {Block::Granite}
                else if y < (if generator>=5{72}else{25}) && hash2(wx ^ (y << 9), wz + 17, 903) < 0.008 {
                    Block::Copper
                } else if y < 12 && hash2(wx, wz, 904) < 0.32 {
                    Block::Slate
                } else if y < sea && hash2(wx, wz, 905) < 0.06 && y >= h-7 {
                    Block::Clay
                } else if hash2(wx ^ (y << 9), wz, 901) < 0.010 {
                    Block::Coal
                } else if y < (if generator>=5{75}else{30}) && hash2(wx ^ (y << 9), wz + 5, 902) < 0.005 {
                    Block::Iron
                } else {
                    Block::Stone
                };
                if generator>=5 && expanse_cave(&noise,wx,y,wz,h) {
                    b=if h<sea&&y<sea{Block::Water}else{Block::Air};
                }else if generator<5 && y > 3 && y < h - 3 {
                    let cave = noise.get([wx as f64 * 0.05, y as f64 * 0.07, wz as f64 * 0.05]);
                    if cave > 0.62 {
                        b = Block::Air;
                    }
                }
                if generator>=2 && h<sea && y==h {
                    b=match biome {
                        Biome::River=>if hash2(wx,wz,1204)>0.60{Block::Gravel}else{Block::Clay},
                        Biome::Lagoon=>if hash2(wx,wz,1200)>0.86 {Block::ShellTile}else{Block::Sand},
                        Biome::Reef=>if hash2(wx,wz,1200)>0.88 {Block::BarnacleStone}else if hash2(wx,wz,1200)>0.34 {Block::ReefStone}else{Block::Sand},
                        Biome::KelpForest=>if hash2(wx,wz,1201)>0.65 {Block::ReefStone}else{Block::Gravel},
                        Biome::VentField=>if hash2(wx,wz,1202)>0.8{Block::TideCrystal}else{Block::Basalt},
                        Biome::TwilightShelf=>if hash2(wx,wz,1202)>0.55{Block::ReefStone}else{Block::Slate},
                        Biome::Abyss=>if hash2(wx,wz,1202)>0.93 {Block::TideCrystal}else{Block::Basalt},
                        Biome::PolarSea=>if hash2(wx,wz,1203)>0.56 {Block::Saltstone}else{Block::Gravel},
                        _=>Block::Sand,
                    };
                }
                if generator>=2 && h<sea && y>2 && y<h-3 && b==Block::Air {b=Block::Water;}
                if generator>0 && y==sea && h<sea && (biome==Biome::Taiga || (generator>=5&&biome==Biome::PolarSea&&hash2(wx.div_euclid(5),wz.div_euclid(5),1219)<0.32)) {b=Block::Ice;}
                blocks[idx(x, y, z)] = b;
            }
            if generator>=2 && h<sea-1 {
                let habitat=hash2(wx,wz,1210);
                let plant=match biome {
                    Biome::VentField if habitat>0.87=>Some(Block::VentStone),
                    Biome::VentField if habitat<0.08=>Some(Block::SeaLamp),
                    Biome::TwilightShelf if habitat<0.08=>Some(Block::IndigoCoral),
                    Biome::TwilightShelf if habitat>0.9=>Some(Block::BarnacleStone),
                    Biome::VentField|Biome::TwilightShelf=>None,
                    Biome::Abyss if generator>=3 && habitat>0.955 && habitat<0.985=>Some(Block::Sinkwell),
                    Biome::KelpForest | Biome::SandShelf if generator>=3 && habitat>0.91 && habitat<0.94=>Some(Block::VentStone),
                    Biome::Reef if habitat>0.92 && habitat<0.948=>Some(Block::WetSponge),
                    Biome::Lagoon if habitat<0.18=>Some(Block::Seagrass),
                    Biome::Lagoon if habitat>0.80&&habitat<0.86=>Some(Block::AmberCoral),
                    Biome::Reef if habitat<0.29 => Some(match (hash2(wx,wz,1211)*3.0) as usize {0=>Block::AmberCoral,1=>Block::RoseCoral,_=>Block::IndigoCoral}),
                    Biome::KelpForest if habitat<0.19 => Some(Block::Kelp),
                    Biome::Abyss if habitat<0.035 => Some(Block::SeaLamp),
                    _ if habitat>0.965 => Some(Block::Shell),
                    _ if habitat<0.12 && biome!=Biome::Abyss => Some(Block::Seagrass),
                    _=>None,
                };
                if let Some(plant)=plant {
                    let height=if plant==Block::Kelp {2+(hash2(wx,wz,1212)*if generator>=5{12.0}else{5.0}) as i32}else if generator>=7&&plant==Block::VentStone{1+(hash2(wx,wz,1212)*3.0) as i32}else if generator>=7&&matches!(plant,Block::AmberCoral|Block::RoseCoral|Block::IndigoCoral){1+(hash2(wx,wz,1212)*2.0) as i32}else{1};
                    for y in h+1..=(h+height).min(sea-1) {blocks[idx(x,y,z)]=plant;}
                }
            }
            if generator>0 && h>sea+1 && h<height-2 && matches!(biome,Biome::Plains|Biome::Forest|Biome::Wetlands|Biome::IslandCoast|Biome::Redwood|Biome::Steppe) && hash2(wx,wz,942)<0.014 {
                blocks[idx(x,h+1,z)]=Block::BerryBush;
            }
        }
    }
    // Trees: scan a border so trees rooted in neighbouring chunks still overlap us.
    for tz in -2..CS + 2 {
        for tx in -2..CS + 2 {
            let wx = ox + tx;
            let wz = oz + tz;
            let h = world_height(&noise, wx, wz,generator);
            let biome=world_biome(&noise,wx,wz,h,generator);
            let height=if generator==0 {tree_at(&noise,wx,wz,h)} else if h>sea+1 && h<height-10 {
                let chance=match biome {Biome::Redwood=>0.035,Biome::Forest=>0.025,Biome::Taiga=>0.026,Biome::Wetlands=>0.012,Biome::Plains=>0.005,Biome::IslandCoast=>0.022,_=>0.0};
                if hash2(wx,wz,77)<chance {Some((if biome==Biome::Redwood {10} else if biome==Biome::Taiga {6} else {4})+(hash2(wx,wz,78)*3.0) as i32)} else {None}
            } else {None};
            let Some(th)=height else {continue;};
            let (log,leaves)=if generator==0 {(Block::Log,Block::Leaves)} else {match biome {Biome::Taiga|Biome::Redwood=>(Block::PineLog,Block::PineLeaves),Biome::Forest=>(Block::BirchLog,Block::BirchLeaves),_=>(Block::Log,Block::Leaves)}};
            let top = h + th;
            for y in h + 1..=top {
                set_local(&mut blocks, tx, y, tz, log, true);
            }
            for dy in -2..=1 {
                let r: i32 = if dy <= -1 { 2 } else { 1 };
                for dx in -r..=r {
                    for dz in -r..=r {
                        if r == 2 && dx.abs() == 2 && dz.abs() == 2 {
                            continue;
                        }
                        if dy == 1 && dx.abs() + dz.abs() > 1 {
                            continue;
                        }
                        if dx == 0 && dz == 0 && dy <= 0 {
                            continue;
                        }
                        set_local(&mut blocks, tx + dx, top + dy, tz + dz, leaves, false);
                    }
                }
            }
        }
    }
    if generator>=2 { marine_structures(seed,&noise,c,&mut blocks,generator); }
    if generator>=4 {shore_ruins(seed,&noise,c,&mut blocks,generator);}
    if generator>=6 {harbor_lodges(seed,&noise,c,&mut blocks,generator);}
    if let Some(edits) = edits {
        for (p, b) in edits {
            let lx = p.x.rem_euclid(CS);
            let lz = p.z.rem_euclid(CS);
            if p.y >= 0 && p.y < height {
                blocks[idx(lx, p.y, lz)] = b;
            }
        }
    }
    blocks
}

/// Candidate calculation is shared by the generator and sounding compass. The same
/// anchor and seabed checks are retained for generator 2.
fn marine_site(seed:u32,noise:&OpenSimplex,gx:i32,gz:i32,generator:u8)->Option<(i32,i32,i32,bool)> {
    let ax=gx*48+8+(hash2(gx,gz,seed^12021)*31.0) as i32;
    let az=gz*48+8+(hash2(gx,gz,seed^12022)*31.0) as i32;
    let y=world_height(noise,ax,az,generator)+1;
    if y<4 || y>sea_level(generator)-6 {return None;}
    if [(-5,-3),(-5,3),(5,-3),(5,3)].iter().any(|&(dx,dz)|{
        let h=world_height(noise,ax+dx,az+dz,generator);h>y+1||h<y-5
    }) {return None;}
    Some((ax,az,y,hash2(gx,gz,seed^12023)>0.48))
}
fn cache_cell(site:(i32,i32,i32,bool))->IVec3 {
    let (ax,az,y,wreck)=site;
    IVec3::new(ax+if wreck {-2}else{1},y+1,az)
}
/// Deterministic structures use world coordinates; adjacent chunks agree without shared mutable state.
fn marine_structures(seed:u32,noise:&OpenSimplex,c:IVec2,blocks:&mut [Block],generator:u8) {
    let ox=c.x*CS;let oz=c.y*CS;
    for gz in (oz-7).div_euclid(48)..=(oz+CS+7).div_euclid(48) {
        for gx in (ox-7).div_euclid(48)..=(ox+CS+7).div_euclid(48) {
            let Some(site)=marine_site(seed,noise,gx,gz,generator) else {continue;};
            let (ax,az,y,wreck)=site;
            let cache=cache_cell(site);
            let station=generator>=7&&sea_level(generator)-y>=38;
            for z in 0..CS {for x in 0..CS {
                let dx=ox+x-ax;let dz=oz+z-az;
                if dx.abs()>5||dz.abs()>3 {continue;}
                let ground=world_height(noise,ox+x,oz+z,generator);
                // Broken hull or old tidal observatory: a foundation with gaps and recoverable materials.
                let floor=if station {dx.abs()<=4&&dz.abs()<=3}else if wreck {dx.abs()<=4 && dz.abs()<=2 && dx.abs()+dz.abs()<7} else {dx.abs()<=4 && dz.abs()<=3};
                if !floor {continue;}
                let base=if station{Block::PressureBrick}else if wreck {Block::Driftwood}else{Block::ReefBrick};
                for yy in (ground+1).min(y)..=y {
                    if yy>ground && yy>0 {blocks[idx(x,yy,z)]=base;}
                }
                if station {
                    // Open flooded habitat with a reusable oxygen bell, illuminated pillars,
                    // and the same salvage-cache coordinate tracked by the sounding compass.
                    for yy in y+1..=y+4 {blocks[idx(x,yy,z)]=Block::Water;}
                    if dx.abs()==4&&dz.abs()==3{
                        for yy in y+1..=y+4{blocks[idx(x,yy,z)]=Block::PressureBrick;}
                        blocks[idx(x,y+5,z)]=Block::SeaLamp;
                    }
                    if dx.abs()<=3&&dz.abs()<=2&&(dx.abs()==3||dz.abs()==2){blocks[idx(x,y+4,z)]=Block::PressureBrick;}
                    if dx==0&&dz==1{blocks[idx(x,y+1,z)]=Block::AirBell;}
                    if dx==0&&dz==-2{blocks[idx(x,y+1,z)]=Block::SeaLamp;}
                    if dx==2&&dz==1{blocks[idx(x,y+1,z)]=Block::TideCrystal;}
                }else if wreck {
                    if dz.abs()==2 && dx.abs()<4 && hash2(ox+x,oz+z,seed^12024)>0.25 {blocks[idx(x,y+1,z)]=Block::Driftwood;}
                    if dx==0 && dz==0 {for yy in y+1..=y+3 {blocks[idx(x,yy,z)]=Block::Driftwood;}}
                    if dx==-2 && dz==0 {blocks[idx(x,y+1,z)]=Block::Shell;}
                    if dx==2 && dz==0 {blocks[idx(x,y+1,z)]=Block::Copper;}
                } else {
                    if dx.abs()==3 && dz.abs()==2 {for yy in y+1..=y+3 {blocks[idx(x,yy,z)]=Block::ReefBrick;}}
                    if dx.abs()==3 && dz.abs()<=2 {blocks[idx(x,y+4,z)]=Block::ReefBrick;}
                    if dx==0 && dz==0 {blocks[idx(x,y+1,z)]=Block::SeaLamp;}
                    if dx==1 && dz==0 {blocks[idx(x,y+1,z)]=Block::TideCrystal;}
                    if dx==-1 && dz==0 {blocks[idx(x,y+1,z)]=Block::Shell;}
                }
                if generator>=3 && ox+x==cache.x && oz+z==cache.z {
                    blocks[idx(x,cache.y,z)]=Block::SalvageCache;
                }
            }}
        }
    }
}

/// Dismantle abandoned coastal shelters for early survival resources.
fn shore_ruins(seed:u32,noise:&OpenSimplex,c:IVec2,blocks:&mut [Block],generator:u8) {
    let sea=sea_level(generator);
    let ox=c.x*CS;let oz=c.y*CS;
    for gz in (oz-4).div_euclid(32)..=(oz+CS+4).div_euclid(32) {
        for gx in (ox-4).div_euclid(32)..=(ox+CS+4).div_euclid(32) {
            let ax=gx*32+6+(hash2(gx,gz,seed^1817)*20.0) as i32;
            let az=gz*32+6+(hash2(gx,gz,seed^1818)*20.0) as i32;
            let y=world_height(noise,ax,az,generator)+1;
            if y<sea+2||y>sea+7||[(3,3),(3,-3),(-3,3),(-3,-3)].iter().any(|&(dx,dz)|(world_height(noise,ax+dx,az+dz,generator)+1-y).abs()>1){continue;}
            for z in 0..CS {for x in 0..CS {
                let dx=ox+x-ax;let dz=oz+z-az;
                if dx.abs()>2||dz.abs()>2 {continue;}
                blocks[idx(x,y-1,z)]=Block::Cobble;
                for dy in 0..4 {blocks[idx(x,y+dy,z)]=Block::Air;}
                if dx.abs()==2&&dz.abs()==2 {for dy in 0..3 {blocks[idx(x,y+dy,z)]=Block::Driftwood;}}
                if dz==2 && dx!=0 {blocks[idx(x,y,z)]=Block::MossBrick;}
                if dx==0&&dz==1 {blocks[idx(x,y,z)]=Block::Workbench;}
                if dx==1&&dz==1 {blocks[idx(x,y,z)]=Block::Kiln;}
                if dz==2 && dx.abs()<2 {blocks[idx(x,y+3,z)]=Block::ReedPanel;}
            }}
        }
    }
}

/// Original frontier lodges and wayposts. Large deterministic grid prevents overlap
/// and every intersecting chunk reconstructs the same piece independently.
fn harbor_site(seed:u32,noise:&OpenSimplex,gx:i32,gz:i32)->Option<(i32,i32,i32,bool)> {
    lodge_site(seed,noise,gx,gz,6)
}
fn lodge_site(seed:u32,noise:&OpenSimplex,gx:i32,gz:i32,generator:u8)->Option<(i32,i32,i32,bool)> {
    let ax=gx*56+10+(hash2(gx,gz,seed^8711)*36.) as i32;
    let az=gz*56+10+(hash2(gx,gz,seed^8712)*36.) as i32;
    let y=world_height(noise,ax,az,generator)+1;
    if !(sea_level(generator)+8..height_limit(generator)-12).contains(&y){return None;}
    for dz in -4..=4 {for dx in -4..=4 {
        if (world_height(noise,ax+dx,az+dz,generator)+1-y).abs()>2{return None;}
    }}
    Some((ax,az,y,hash2(gx,gz,seed^8713)>0.68))
}
fn harbor_lodges(seed:u32,noise:&OpenSimplex,c:IVec2,blocks:&mut [Block],generator:u8){
    let (ox,oz)=(c.x*CS,c.y*CS);
    for gz in (oz-4).div_euclid(56)..=(oz+CS+4).div_euclid(56){for gx in (ox-4).div_euclid(56)..=(ox+CS+4).div_euclid(56){
        let Some((ax,az,y,tower))=lodge_site(seed,noise,gx,gz,generator)else{continue;};
        for z in 0..CS {for x in 0..CS {
            let dx=x+ox-ax;let dz=z+oz-az;
            if dx.abs()>3||dz.abs()>3{continue;}
            // Fill the foundation down to the local column before clearing headroom.
            let ground=world_height(noise,x+ox,z+oz,generator);
            for fy in ground.min(y-1)..y {blocks[idx(x,fy,z)]=Block::StoneBricks;}
            for dy in 0..=8{blocks[idx(x,y+dy,z)]=Block::Air;}
            let edge=dx.abs()==3||dz.abs()==3;
            let door=dz == -3&&dx==0;
            let corner=dx.abs()==3&&dz.abs()==3;
            if tower {
                if corner{for dy in 0..=5{blocks[idx(x,y+dy,z)]=Block::StoneBricks;}}
                if edge&&!door{blocks[idx(x,y,z)]=Block::Basalt;}
                if dx.abs()<=2&&dz.abs()<=2{blocks[idx(x,y+5,z)]=Block::Planks;}
                if corner{blocks[idx(x,y+6,z)]=Block::Lantern;}
                if dx==0&&dz==0{blocks[idx(x,y,z)]=Block::TrailMarker;}
            } else {
                if edge{for dy in 0..3{
                    if door&&dy<2{continue;}
                    if dy==1&&!corner&&(dx==0||dz==0)&&!door{continue;}
                    blocks[idx(x,y+dy,z)]=if corner{Block::PineLog}else{Block::PinePlanks};
                }}
                // Stepped roof and open door, with craft stations at ground level.
                blocks[idx(x,y+3+(3-dx.abs())/2,z)]=Block::SlateTile;
                if dx==0&&dz==2{blocks[idx(x,y,z)]=Block::Workbench;}
                if dx==1&&dz==2{blocks[idx(x,y,z)]=Block::Kiln;}
                if dx==-1&&dz==2{blocks[idx(x,y,z)]=Block::Lantern;}
            }
        }}
    }}
}

fn set_local(blocks: &mut [Block], x: i32, y: i32, z: i32, b: Block, overwrite_leaves: bool) {
    if x < 0 || x >= CS || z < 0 || z >= CS || y < 0 || y >= (blocks.len()/(CS*CS) as usize) as i32 {
        return;
    }
    let i = idx(x, y, z);
    let cur = blocks[i];
    if cur == Block::Air || (overwrite_leaves && matches!(cur,Block::Leaves|Block::PineLeaves|Block::BirchLeaves|Block::BerryBush)) {
        blocks[i] = b;
    }
}

impl VoxelWorld {
    pub fn new(seed: u32, generator:u8) -> Self {
        Self {
            seed,
            generator,
            noise: OpenSimplex::new(seed),
            chunks: HashMap::new(),
            edits: HashMap::new(),
            storage: HashMap::new(),camp:None,fluid_queue:VecDeque::new(),fluid_pending:HashSet::new(),
        }
    }

    pub fn height_limit(&self)->i32 {height_limit(self.generator)}
    pub fn sea_level(&self)->i32 {sea_level(self.generator)}
    pub fn add_edit(&mut self, p: IVec3, b: Block) {
        if p.y>=0 && p.y<self.height_limit() && p.x.unsigned_abs()<1_000_000 && p.z.unsigned_abs()<1_000_000 && !b.is_item() {self.edits.entry(chunk_of(p)).or_default().insert(p, b);}
    }

    pub fn column_height(&self, wx: i32, wz: i32) -> i32 {
        world_height(&self.noise, wx, wz,self.generator)
    }

    pub fn biome_name(&self,x:i32,z:i32)->&'static str {world_biome(&self.noise,x,z,self.column_height(x,z),self.generator).name()}

    /// Synchronous generation, only used for the few chunks around the spawn point.
    pub fn ensure_chunk(&mut self, c: IVec2) {
        if !self.chunks.contains_key(&c) {
            let data = generate_chunk(self.seed, c, self.edits.get(&c).cloned(),self.generator);
            self.chunks.insert(c, data);
            self.resume_fluid(c);
        }
    }

    pub fn get(&self, p: IVec3) -> Block {
        if p.y < 0 {
            return Block::Bedrock;
        }
        if p.y >= self.height_limit() {
            return Block::Air;
        }
        match self.chunks.get(&chunk_of(p)) {
            Some(chunk) => chunk[idx(p.x.rem_euclid(CS), p.y, p.z.rem_euclid(CS))],
            None => Block::Air,
        }
    }

    /// Like `get`, but unloaded terrain counts as solid so the player never falls into the void.
    pub fn solid_for_physics(&self, p: IVec3) -> bool {
        if p.y < 0 {
            return true;
        }
        if p.y >= self.height_limit() {
            return false;
        }
        match self.chunks.get(&chunk_of(p)) {
            Some(chunk) => chunk[idx(p.x.rem_euclid(CS), p.y, p.z.rem_euclid(CS))].is_solid(),
            None => true,
        }
    }

    /// Sets a block and returns every chunk that needs remeshing.
    pub fn set_block(&mut self, p: IVec3, b: Block) -> Vec<IVec2> {
        if p.y < 0 || p.y >= self.height_limit() {
            return Vec::new();
        }
        let c = chunk_of(p);
        let Some(chunk) = self.chunks.get_mut(&c) else { return Vec::new(); };
        let lx = p.x.rem_euclid(CS);
        let lz = p.z.rem_euclid(CS);
        let old=chunk[idx(lx,p.y,lz)];
        if old==b{return Vec::new();}
        chunk[idx(lx, p.y, lz)] = b;
        self.edits.entry(c).or_default().insert(p, b);
        if b!=Block::SupplyCrate {self.storage.remove(&p);}
        if b!=Block::CampMat && self.camp==Some(p) {self.camp=None;}
        let mut dirty = vec![c];
        let halo=if self.generator>=5{7}else{1};
        if lx <= halo {
            dirty.push(c + IVec2::new(-1, 0));
        }
        if lx >= CS - 1 - halo {
            dirty.push(c + IVec2::new(1, 0));
        }
        if lz <= halo {
            dirty.push(c + IVec2::new(0, -1));
        }
        if lz >= CS - 1 - halo {
            dirty.push(c + IVec2::new(0, 1));
        }
        // Ambient occlusion samples diagonal neighbours at chunk corners.
        let dx=if lx<=halo {-1} else if lx>=CS-1-halo {1} else {0};
        let dz=if lz<=halo {-1} else if lz>=CS-1-halo {1} else {0};
        if dx!=0 && dz!=0 {dirty.push(c+IVec2::new(dx,dz));}
        if self.generator>=5 {self.wake_fluid(p);}
        dirty
    }

    // Only local changed cells are scheduled. Open ocean is never scanned.
    fn wake_one(&mut self,p:IVec3){
        if p.y<0||p.y>=self.height_limit()||!self.chunks.contains_key(&chunk_of(p))||self.fluid_pending.len()>=32768{return;}
        if self.fluid_pending.insert(p){self.fluid_queue.push_back(p);}
    }
    fn wake_fluid(&mut self,p:IVec3){
        for d in [IVec3::ZERO,IVec3::Y,IVec3::NEG_Y,IVec3::X,IVec3::NEG_X,IVec3::Z,IVec3::NEG_Z]{self.wake_one(p+d);}
        // Support edits can change the direction of a neighbouring stream.
        for d in [IVec3::X,IVec3::NEG_X,IVec3::Z,IVec3::NEG_Z]{self.wake_one(p+IVec3::Y+d);}
    }
    fn resume_fluid(&mut self,c:IVec2){
        if self.generator<5{return;}
        let mut wake=Vec::new();
        for dz in -1..=1{for dx in -1..=1{
            let cc=c+IVec2::new(dx,dz);
            if let Some(edits)=self.edits.get(&cc){for (&p,&b) in edits{
                // Resume stored flow, sources, or a recently opened wall at a loaded border.
                if cc==c|| (p.x-c.x*CS).clamp(-1,16)==p.x-c.x*CS&&(p.z-c.y*CS).clamp(-1,16)==p.z-c.y*CS{
                    if b.is_water()||b==Block::Air||b.is_solid(){wake.push(p);}
                }
            }}
        }}
        for p in wake{self.wake_fluid(p);}
    }
    fn fluid_desired(&self,p:IVec3)->Block{
        let old=self.get(p);
        if old!=Block::Air&&!old.is_flow(){return old;}
        if self.get(p+IVec3::Y).is_water(){return Block::FallingWater;}
        let mut level=9;
        for d in [IVec3::X,IVec3::NEG_X,IVec3::Z,IVec3::NEG_Z]{
            let n=p+d;
            if !self.chunks.contains_key(&chunk_of(n)){continue;}
            let b=self.get(n);
            if !b.is_water(){continue;}
            let down=self.get(n-IVec3::Y);
            // Falling columns spread only when they encounter support.
            if !(down.is_solid()||down==Block::Water||down.is_aquatic_plant()){continue;}
            let source=b.water_level().unwrap_or(0);
            let strength=if source==8{0}else{source};
            if strength<7{level=level.min(strength+1);}
        }
        Block::from_water_level(level)
    }
    fn fluid_step(&mut self,budget:usize)->HashSet<IVec2>{
        let mut dirty=HashSet::new();
        let count=self.fluid_queue.len().min(budget);
        for _ in 0..count{
            let Some(p)=self.fluid_queue.pop_front()else{break};
            self.fluid_pending.remove(&p);
            if !self.chunks.contains_key(&chunk_of(p)){continue;}
            let current=self.get(p);
            let below=p-IVec3::Y;
            if matches!(current,Block::Sand|Block::Gravel)&&p.y>0
                &&(self.get(below)==Block::Air||self.get(below).water_level().is_some()){
                dirty.extend(self.set_block(below,current));dirty.extend(self.set_block(p,Block::Air));continue;
            }
            let desired=self.fluid_desired(p);
            if desired!=self.get(p){dirty.extend(self.set_block(p,desired));}
        }
        dirty
    }

    /// Liquid height matches the rendered surface, including waterlogged plants.
    pub fn liquid_surface(&self,p:IVec3)->f32 {
        if self.get(p+IVec3::Y).is_water() {p.y as f32+1.0}else{p.y as f32+self.get(p).liquid_height()}
    }
    pub fn submerged(&self,pos:Vec3)->bool {
        let p=pos.floor().as_ivec3();
        if !self.get(p).is_water(){return false;}
        if self.get(p+IVec3::Y).is_water(){return true;}
        let corner=|x:i32,z:i32|{
            let mut sum=0.;let mut n=0.;
            for dz in -1..=0{for dx in -1..=0{
                let q=IVec3::new(x+dx,p.y,z+dz);let b=self.get(q);
                if b.is_water(){if self.get(q+IVec3::Y).is_water()||b==Block::FallingWater{return 1.0;}
                    let weight=if b.is_flow(){1.0}else{4.0};sum+=b.liquid_height()*weight;n+=weight;}
            }}if n>0.{sum/n}else{0.}
        };
        let x=pos.x-p.x as f32;let z=pos.z-p.z as f32;
        let a=corner(p.x,p.z);let b=corner(p.x+1,p.z);let c=corner(p.x,p.z+1);let d=corner(p.x+1,p.z+1);
        // Match the exact two triangles of the visible mesh, not a bilinear approximation.
        let surface=if x<=z{a+(d-c)*x+(c-a)*z}else{a+(b-a)*x+(d-b)*z};
        pos.y < p.y as f32+surface
    }
    pub fn horizontal_current(&self,pos:Vec3)->Vec2{
        let p=pos.floor().as_ivec3();
        if !self.submerged(pos)||!self.get(p).is_flow(){return Vec2::ZERO;}
        let h=self.get(p).liquid_height();
        let mut v=Vec2::ZERO;
        for d in [IVec3::X,IVec3::NEG_X,IVec3::Z,IVec3::NEG_Z]{
            let b=self.get(p+d);if b.is_water(){v+=Vec2::new(d.x as f32,d.z as f32)*(h-b.liquid_height()).max(0.);}
        }v.clamp_length_max(1.0)*1.8
    }
    /// The first solid block below an uninterrupted water column sets its current.
    /// Bounded to eight cells; barriers, empty cells and unloaded terrain stop flow.
    pub fn vertical_current(&self,pos:Vec3)->f32 {
        if !self.submerged(pos) {return 0.0;}
        let cell=pos.floor().as_ivec3();
        for dy in 1..=8 {
            match self.get(cell-IVec3::Y*dy) {
                Block::VentStone=>return 2.4,
                Block::Sinkwell=>return -2.4,
                b if b.is_water()=>{},
                _=>break,
            }
        }
        0.0
    }
    /// Query only deterministic nearby sites; never generate chunks or resurrect a looted cache.
    pub fn nearest_cache(&self,pos:Vec3)->Option<IVec3> {
        if self.generator<3{return None;}
        let cell=pos.floor().as_ivec3();
        let gx=cell.x.div_euclid(48);let gz=cell.z.div_euclid(48);
        let mut best=None;let mut nearest=240.0f32.powi(2);
        for dz in -5..=5 {for dx in -5..=5 {
            let Some(site)=marine_site(self.seed,&self.noise,gx+dx,gz+dz,self.generator) else {continue;};
            let p=cache_cell(site);let c=chunk_of(p);
            if self.edits.get(&c).and_then(|e|e.get(&p)).is_some_and(|b|*b!=Block::SalvageCache){continue;}
            if self.chunks.contains_key(&c)&&self.get(p)!=Block::SalvageCache{continue;}
            let d=p.as_vec3().distance_squared(pos);
            if d<nearest{nearest=d;best=Some(p);}
        }}
        best
    }
    /// Avoid invisible air pockets when harvesting waterlogged plants or submerged blocks.
    pub fn replacement_after_break(&self,p:IVec3)->Block {
        if self.generator>=5 && !self.get(p).is_aquatic_plant(){return Block::Air;}
        if self.get(p).is_aquatic_plant() || [IVec3::Y,IVec3::X,IVec3::NEG_X,IVec3::Z,IVec3::NEG_Z].iter().any(|d|self.get(p+*d).is_water()) {Block::Water}else{Block::Air}
    }
    pub fn find_deep_start(&self)->Option<Vec3>{
        if self.generator<7{return None;}
        let origin=self.find_spawn().floor().as_ivec3();
        for r in (0i32..=1024).step_by(16){
            for dz in (-r..=r).step_by(16){for dx in (-r..=r).step_by(16){
                if dx.abs()!=r&&dz.abs()!=r{continue;}
                let (x,z)=(origin.x+dx,origin.z+dz);
                if self.column_height(x,z)<=self.sea_level()-if self.generator>=8{96}else{54}{
                    return Some(Vec3::new(x as f32+0.5,self.sea_level() as f32-if self.generator>=8{64.0}else{32.0},z as f32+0.5));
                }
            }}
        }
        None
    }
    pub fn find_reef_start(&self)->Option<Vec3> {
        if self.generator<2{return None;}
        // Find a shallow reef or kelp habitat close to the already selected coastal spawn.
        let spawn=self.find_spawn();let origin=spawn.floor().as_ivec3();
        let mut fallback=None;
        for radius in (0i32..=768).step_by(8) {for dz in (-radius..=radius).step_by(8) {for dx in (-radius..=radius).step_by(8) {
            if dx.abs()!=radius && dz.abs()!=radius {continue;}
            let x=origin.x+dx;let z=origin.z+dz;let h=self.column_height(x,z);
            if h>self.sea_level()-5||h<8 {continue;}
            let pos=Vec3::new(x as f32+0.5,self.sea_level() as f32-2.2,z as f32+0.5);
            if fallback.is_none(){fallback=Some(pos);}
            if matches!(world_biome(&self.noise,x,z,h,self.generator),Biome::Reef|Biome::KelpForest|Biome::Lagoon){return Some(pos);}
        }}}
        fallback
    }

    pub fn find_spawn(&self) -> Vec3 {
        if self.generator>=2 {
            // Prefer a dry coast with an ocean on at least one side. Spiral instead of a one-way walk.
            for radius in (0i32..=1024).step_by(8) {for dz in (-radius..=radius).step_by(8) {for dx in (-radius..=radius).step_by(8) {
                if dx.abs()!=radius && dz.abs()!=radius {continue;}
                let h=self.column_height(dx,dz);
                if h>=self.sea_level()+1 && h<=self.sea_level()+5 && [(24,0),(-24,0),(0,24),(0,-24)].iter().any(|&(x,z)|self.column_height(dx+x,dz+z)<=self.sea_level()-3) {
                    return Vec3::new(dx as f32+0.5,h as f32+1.0,dz as f32+0.5);
                }
            }}}
        }
        for i in 0..400 {
            let x = i * 6;
            let h = self.column_height(x, 0);
            if h > self.sea_level() + 1 {
                return Vec3::new(x as f32 + 0.5, h as f32 + 1.0, 0.5);
            }
        }
        Vec3::new(0.5, (self.sea_level() + 4) as f32, 0.5)
    }

    pub fn all_edits(&self) -> Vec<([i32; 3], u8)> {
        let mut out = Vec::new();
        for map in self.edits.values() {
            for (p, b) in map {
                out.push(([p.x, p.y, p.z], *b as u8));
            }
        }
        out
    }
}

// ---------------------------------------------------------------- meshing

const PAD: i32 = 2;
const PX: usize = (CS + PAD * 2) as usize;


/// A chunk plus a 2-block border copied from its neighbours, so meshing needs no world access
/// and can run on a worker thread.
pub struct Padded {
    d: Vec<Block>,
    /// Highest solid block of each column (-1 if none); drives skylight.
    top: Vec<i32>,
    origin: IVec2,
    height:i32,
    sea:i32,
    occupied_height:i32,
    light_chunks:Option<HashMap<IVec2,Vec<Block>>>,
    light:std::sync::OnceLock<Vec<u8>>,
}

impl Padded {
    pub fn build(world: &VoxelWorld, c: IVec2) -> Self {
        let height=world.height_limit();
        let mut d = vec![Block::Air; PX * (height+PAD*2) as usize * PX];
        let mut top = vec![-1i32; PX * PX];
        let mut occupied_height=1;
        for pz in 0..PX {
            for px in 0..PX {
                let wx = c.x * CS + px as i32 - PAD;
                let wz = c.y * CS + pz as i32 - PAD;
                let cc = IVec2::new(wx.div_euclid(CS), wz.div_euclid(CS));
                let lx = wx.rem_euclid(CS);
                let lz = wz.rem_euclid(CS);
                if let Some(chunk) = world.chunks.get(&cc) {
                    let mut found = false;
                    for y in (0..height).rev() {
                        let b = chunk[idx(lx, y, lz)];
                        if b!=Block::Air {occupied_height=occupied_height.max(y+1);}
                        d[Self::i(px, (y + PAD) as usize, pz)] = b;
                        if !found && b.is_solid() {
                            top[pz * PX + px] = y;
                            found = true;
                        }
                    }
                }
                for y in 0..PAD as usize {
                    d[Self::i(px, y, pz)] = Block::Stone;
                }
            }
        }
        let light_chunks=if world.generator>=5 {
            let mut chunks=HashMap::new();
            for dz in -1..=1{for dx in -1..=1{
                let k=c+IVec2::new(dx,dz);
                if let Some(data)=world.chunks.get(&k){chunks.insert(k,data.clone());}
            }}
            Some(chunks)
        } else {None};
        Self { d, top, origin:c*CS,height,sea:world.sea_level(),occupied_height,light_chunks,light:std::sync::OnceLock::new() }
    }

    fn i(x: usize, y: usize, z: usize) -> usize {
        (y * PX + z) * PX + x
    }

    fn get(&self, x: i32, y: i32, z: i32) -> Block {
        let (px, py, pz) = (x + PAD, y + PAD, z + PAD);
        if px < 0 || pz < 0 || py < 0 || px >= PX as i32 || pz >= PX as i32 || py >= self.height+PAD*2 {
            return Block::Air;
        }
        self.d[Self::i(px as usize, py as usize, pz as usize)]
    }

    fn block_light(&self,x:i32,y:i32,z:i32)->f32{
        let Some(chunks)=&self.light_chunks else{return 0.0};
        let light=self.light.get_or_init(||bake_local_light(chunks,self.origin/CS,self.height));
        let (x,y,z)=(x+PAD,y+PAD,z+PAD);
        if x<0||x>=PX as i32||z<0||z>=PX as i32||y<0||y>=self.height+PAD*2{return 0.0}
        let n=light[Self::i(x as usize,y as usize,z as usize)] as f32;
        n/8.0*0.95
    }
    /// Fake skylight: full brightness above the highest solid block, fading with depth under cover.
    fn sky(&self, x: i32, y: i32, z: i32) -> f32 {
        let (px, pz) = (x + PAD, z + PAD);
        if px < 0 || pz < 0 || px >= PX as i32 || pz >= PX as i32 {
            return 1.0;
        }
        let top = self.top[pz as usize * PX + px as usize];
        if y > top {
            1.0
        } else {
            let depth = (top - y + 1) as i32;
            0.12 + 0.88 * 0.82f32.powi(depth)
        }
    }
}

/// Baked, occluded local lighting (no dynamic material swaps or flickering).
/// Eight-cell halo covers every source within range of the mesh border.
fn bake_local_light(chunks:&HashMap<IVec2,Vec<Block>>,c:IVec2,h:i32)->Vec<u8>{
    use std::collections::VecDeque;
    const BORDER:i32=10;
    const W:i32=CS+2*BORDER;
    let plane=(W*W) as usize;
    let index=|x:i32,y:i32,z:i32| y as usize*plane+z as usize*W as usize+x as usize;
    let mut values=vec![0u8;plane*h as usize];
    let mut solid=vec![false;values.len()];
    let mut q=VecDeque::new();
    let ox=c.x*CS-BORDER;let oz=c.y*CS-BORDER;
    for z in 0..W{for x in 0..W {
        let wx=ox+x;let wz=oz+z;
        let cc=IVec2::new(wx.div_euclid(CS),wz.div_euclid(CS));
        let Some(chunk)=chunks.get(&cc) else{continue};
        for y in 0..h{
            let b=chunk[idx(wx.rem_euclid(CS),y,wz.rem_euclid(CS))];let i=index(x,y,z);
            solid[i]=b.is_solid();
            if b.is_luminous(){values[i]=8;q.push_back((x,y,z));}
        }
    }}
    while let Some((x,y,z))=q.pop_front(){
        let level=values[index(x,y,z)];
        if level<=1{continue}
        for (dx,dy,dz) in [(1,0,0),(-1,0,0),(0,1,0),(0,-1,0),(0,0,1),(0,0,-1)]{
            let (a,b,c)=(x+dx,y+dy,z+dz);
            if a<0||a>=W||b<0||b>=h||c<0||c>=W{continue}
            let i=index(a,b,c);
            if !solid[i]&&values[i]<level-1 {values[i]=level-1;q.push_back((a,b,c));}
        }
    }
    let mut out=vec![0;PX*(h+PAD*2) as usize*PX];
    for y in 0..h{for z in 0..PX{for x in 0..PX{
        out[Padded::i(x,(y+PAD) as usize,z)]=values[index(x as i32+BORDER-PAD,y,z as i32+BORDER-PAD)];
    }}}
    out
}

struct Buf {
    pos: Vec<[f32; 3]>,
    nor: Vec<[f32; 3]>,
    uv: Vec<[f32; 2]>,
    col: Vec<[f32; 4]>,
    idx: Vec<u32>,
}

impl Buf {
    fn new() -> Self {
        Self {
            pos: Vec::new(),
            nor: Vec::new(),
            uv: Vec::new(),
            col: Vec::new(),
            idx: Vec::new(),
        }
    }

    fn into_mesh(self) -> Option<Mesh> {
        if self.pos.is_empty() {
            return None;
        }
        let mut mesh = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default());
        mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, self.pos);
        mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, self.nor);
        mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, self.uv);
        mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, self.col);
        mesh.insert_indices(Indices::U32(self.idx));
        Some(mesh)
    }
}

// normal, U axis, V axis (U x V == normal so winding is counter-clockwise), face kind, shade
const FACES: [([i32; 3], [i32; 3], [i32; 3], Face, f32); 6] = [
    ([1, 0, 0], [0, 1, 0], [0, 0, 1], Face::Side, 0.8),
    ([-1, 0, 0], [0, 0, 1], [0, 1, 0], Face::Side, 0.8),
    ([0, 1, 0], [0, 0, 1], [1, 0, 0], Face::Top, 1.0),
    ([0, -1, 0], [1, 0, 0], [0, 0, 1], Face::Bottom, 0.5),
    ([0, 0, 1], [1, 0, 0], [0, 1, 0], Face::Side, 0.65),
    ([0, 0, -1], [0, 1, 0], [1, 0, 0], Face::Side, 0.65),
];
const CORNERS: [(i32, i32); 4] = [(0, 0), (1, 0), (1, 1), (0, 1)];
const AO_LEVELS: [f32; 4] = [0.55, 0.72, 0.87, 1.0];

fn natural_uv(b:Block,face:Face,x:i32,z:i32,uv:(f32,f32))->(f32,f32){
    if face!=Face::Top || !matches!(b,Block::Grass|Block::Leaves|Block::PineLeaves|Block::BirchLeaves|Block::Stone|Block::Sand|Block::Dirt|Block::Moss|Block::Snow|Block::Gravel) {return uv;}
    let (u,v)=uv;
    match ((hash2(x,z,1349)*4.0) as u32).min(3) {
        0=>(u,v),1=>(1.0-v,u),2=>(1.0-u,1.0-v),_=>(v,1.0-u)
    }
}
/// Vertex depth tint shares the same four neighbouring columns at every chunk seam.
fn water_vertex_tint(pad:&Padded,x:i32,y:i32,z:i32)->[f32;4]{
    let max_depth=if pad.sea==130{78}else if pad.sea>=DEEPWATER_SEA{36}else{12};
    let mut depth=0.;
    for dz in -1..=0 {for dx in -1..=0 {
        let px=(x+dx+PAD) as usize;let pz=(z+dz+PAD) as usize;
        let ground=pad.top[pz*PX+px];
        depth+=(y-ground).clamp(0,max_depth) as f32*0.25;
    }}
    let shallow=(1.0-depth/max_depth as f32).clamp(0.0,1.0);
    // Underlying texture is teal-blue. Deep water darkens red/green while
    // the shore retains its brighter hue; no changing texture phase.
    let shelf=shallow.powi(4);
    [0.13+0.87*shelf,0.14+0.86*shelf,0.53+0.47*shallow,0.98-0.31*shelf]
}
fn face_uv(face: Face, u: &[i32; 3], cu: i32, cv: i32) -> (f32, f32) {
    if face == Face::Side {
        if u[1] == 1 {
            (cv as f32, 1.0 - cu as f32)
        } else {
            (cu as f32, 1.0 - cv as f32)
        }
    } else {
        (cu as f32, cv as f32)
    }
}

fn append_plant(buf:&mut Buf,b:Block,x:i32,y:i32,z:i32) {
    // Small non-overlapping box features. No alpha cutout, blended planes or coplanar faces.
    // Waterlogged visuals can be seen from every direction without becoming a collision obstacle.
    let boxes:&[([f32;3],[f32;3])]=match b {
        Block::CropShoot=>&[([0.30,0.0,0.32],[0.42,0.24,0.44]),([0.58,0.0,0.56],[0.70,0.30,0.68])],
        Block::CropYoung=>&[([0.28,0.0,0.30],[0.40,0.49,0.42]),([0.60,0.0,0.56],[0.72,0.60,0.68]),([0.30,0.28,0.42],[0.45,0.40,0.65])],
        Block::CropRipe=>&[([0.28,0.0,0.30],[0.40,0.72,0.42]),([0.60,0.0,0.56],[0.72,0.79,0.68]),([0.20,0.72,0.23],[0.48,0.91,0.49]),([0.52,0.79,0.48],[0.80,0.98,0.76])],
        Block::Kelp=>&[([0.44,0.0,0.42],[0.56,1.0,0.58]),([0.18,0.24,0.46],[0.44,0.45,0.54]),([0.56,0.60,0.44],[0.83,0.80,0.56])],
        Block::Seagrass=>&[([0.23,0.0,0.24],[0.35,0.60,0.36]),([0.60,0.0,0.52],[0.72,0.82,0.64]),([0.42,0.0,0.68],[0.52,0.43,0.80])],
        Block::Shell=>&[([0.26,0.0,0.30],[0.72,0.20,0.68]),([0.35,0.20,0.36],[0.63,0.34,0.62])],
        _=>&[([0.31,0.0,0.31],[0.69,0.43,0.69]),([0.17,0.23,0.40],[0.30,0.72,0.58]),([0.70,0.24,0.38],[0.84,0.62,0.55]),([0.44,0.44,0.40],[0.57,0.85,0.60])],
    };
    for &(lo,hi) in boxes {
        for (n,u,v,face,shade) in FACES.iter() {
            let base=buf.pos.len() as u32;
            for (cu,cv) in CORNERS.iter() {
                let mut p=[0.0;3];for a in 0..3 {let f=(n[a].max(0)+cu*u[a]+cv*v[a]) as f32;p[a]=[x,y,z][a] as f32+lo[a]+(hi[a]-lo[a])*f;}
                let (tx,ty)=face_uv(*face,u,*cu,*cv);
                buf.pos.push(p);buf.nor.push([n[0] as f32,n[1] as f32,n[2] as f32]);buf.uv.push(tile_uv(b.tile(*face),tx,ty));
                let l=shade*0.87;buf.col.push(if b.is_crop(){[l,l,l,1.0]}else{[l*0.78,l*0.94,l,1.0]});
            }
            buf.idx.extend([base,base+1,base+2,base,base+2,base+3]);
        }
    }
}

/// Surface accents are purely visual: there are no new block IDs, collision
/// cells or save edits. Their placement is deterministic in world coordinates.
/// Rebuilding after mining/placing automatically removes accents from covered cells.
fn detail_kind(pad:&Padded,b:Block,x:i32,y:i32,z:i32)->u8{
    if !matches!(b,Block::Grass|Block::Moss)||y<=pad.sea+1||y>=pad.height-1||pad.get(x,y+1,z)!=Block::Air{return 0;}
    let wx=x+pad.origin.x;let wz=z+pad.origin.y;
    // Prefer open grassy patches; occasional understory greenery remains.
    if pad.sky(x,y+1,z)<0.42{return 0;}
    let cluster=hash2(wx.div_euclid(5),wz.div_euclid(5),3459);
    let r=hash2(wx,wz,3461);
    let density=(if b==Block::Moss{0.19}else{0.11})+cluster*0.13;
    if r<0.018 {if hash2(wx,wz,3462)>0.5{2}else{3}}
    else if r<density{1}else{0}
}
fn detail_box(buf:&mut Buf,lo:[f32;3],hi:[f32;3],tile:Block,tint:[f32;3]){
    for (n,u,v,face,shade) in FACES.iter(){
        // The root and bloom touch other terrain/mesh. Omit underside
        // faces (never seen from standing height) to avoid coplanar faces.
        if *face==Face::Bottom{continue;}
        let base=buf.pos.len() as u32;
        for (cu,cv) in CORNERS.iter(){
            let p: [f32;3]=std::array::from_fn(|a|lo[a]+(hi[a]-lo[a])*(n[a].max(0)+cu*u[a]+cv*v[a]) as f32);
            let (tx,ty)=face_uv(*face,u,*cu,*cv);
            buf.pos.push(p);buf.nor.push([n[0] as f32,n[1] as f32,n[2] as f32]);
            buf.uv.push(tile_uv(tile.tile(*face),tx,ty));
            buf.col.push([shade*tint[0],shade*tint[1],shade*tint[2],1.0]);
        }
        buf.idx.extend([base,base+1,base+2,base,base+2,base+3]);
    }
}
fn append_surface_detail(buf:&mut Buf,pad:&Padded,b:Block,x:i32,y:i32,z:i32){
    let kind=detail_kind(pad,b,x,y,z);
    if kind==0{return}
    let wx=x+pad.origin.x;let wz=z+pad.origin.y;
    let cx=x as f32+0.32+hash2(wx,wz,3463)*0.34;
    let cz=z as f32+0.32+hash2(wx,wz,3464)*0.34;
    let fy=(y+1) as f32;
    let h=0.24+hash2(wx,wz,3465)*0.20;
    let blade=|buf:&mut Buf,dx:f32,dz:f32,height:f32,w:f32|{
        detail_box(buf,[cx+dx-w,fy,cz+dz-w],[cx+dx+w,fy+height,cz+dz+w],
            Block::Leaves,[0.92,1.20,0.87]);
    };
    if kind==1{
        blade(buf,-0.12,-0.05,h*0.72,0.040);
        blade(buf,0.02,0.08,h,0.045);
        blade(buf,0.14,-0.06,h*0.56,0.035);
    }else{
        blade(buf,0.0,0.0,h,0.042);
        let flower=if kind==2{Block::AmberCoral}else{Block::RoseCoral};
        detail_box(buf,[cx-0.12,fy+h,cz-0.12],[cx+0.12,fy+h+0.11,cz+0.12],flower,[1.0,1.0,1.0]);
        blade(buf,-0.12,0.10,h*0.46,0.035);
    }
}

/// Each corner samples its four neighbouring cells. Shared corners are identical
/// across chunk borders; a falling/covered column takes precedence.
fn liquid_corner(pad:&Padded,x:i32,y:i32,z:i32)->f32{
    let mut sum=0.0;let mut n=0.0;
    for dz in -1..=0{for dx in -1..=0{
        let b=pad.get(x+dx,y,z+dz);
        if b.is_water(){
            if pad.get(x+dx,y+1,z+dz).is_water()||b==Block::FallingWater{return 1.0;}
            let weight=if b.is_flow(){1.0}else{4.0};
            sum+=b.liquid_height()*weight;n+=weight;
        }
    }}
    if n>0.0{sum/n}else{0.0}
}
fn water_top(buf:&mut Buf,pad:&Padded,x:i32,y:i32,z:i32,w:i32,d:i32,sloped:bool){
    let base=buf.pos.len() as u32;
    for (vx,vz) in [(x,z),(x,z+d),(x+w,z+d),(x+w,z)]{
        let h=y as f32+if sloped{liquid_corner(pad,vx,y,vz)}else{0.875};
        buf.pos.push([vx as f32,h,vz as f32]);buf.nor.push([0.0,1.0,0.0]);
        buf.uv.push([vx as f32*0.25,vz as f32*0.25]);buf.col.push(water_vertex_tint(pad,vx,y,vz));
    }
    buf.idx.extend([base,base+1,base+2,base,base+2,base+3]);
}
/// Flat ocean surfaces still merge. Only the edges of flowing streams need
/// individual sloped quads, avoiding a 256-quad ocean regression.
fn merge_water_tops(pad:&Padded,buf:&mut Buf){
    for y in 0..pad.occupied_height{
        let mut mask=[None;(CS*CS) as usize];
        for z in 0..CS{for x in 0..CS{
            if !pad.get(x,y,z).is_water()||pad.get(x,y+1,z)!=Block::Air{continue;}
            let flat=[(x,z),(x+1,z),(x,z+1),(x+1,z+1)].iter().all(|&(x,z)|(liquid_corner(pad,x,y,z)-0.875).abs()<0.0001);
            let tint=water_vertex_tint(pad,x,y,z);
            let constant=[(x+1,z),(x,z+1),(x+1,z+1)].iter().all(|&(vx,vz)|water_vertex_tint(pad,vx,y,vz)==tint);
            if flat&&constant{mask[(z*CS+x) as usize]=Some(tint);}else{water_top(buf,pad,x,y,z,1,1,!flat);}
        }}
        for z in 0..CS{for x in 0..CS{
            let Some(tint)=mask[(z*CS+x) as usize]else{continue;};
            let mut w=1;while x+w<CS&&mask[(z*CS+x+w) as usize]==Some(tint){w+=1;}
            let mut d=1;while z+d<CS&&(0..w).all(|dx|mask[((z+d)*CS+x+dx) as usize]==Some(tint)){d+=1;}
            for dz in 0..d{for dx in 0..w{mask[((z+dz)*CS+x+dx) as usize]=None;}}
            water_top(buf,pad,x,y,z,w,d,false);
        }}
    }
}

/// Emit only the exposed face rectangles of a partial voxel. At touching
/// cell boundaries subtract the adjacent solid's projected bounds, so
/// identical slabs merge visually without overlapping coplanar geometry.
fn append_shape(buf:&mut Buf,pad:&Padded,b:Block,x:i32,y:i32,z:i32,lo:[f32;3],hi:[f32;3]){
    let cell=[x,y,z];
    for (n,u,v,face,shade) in FACES.iter(){
        let a=n.iter().position(|&d|d!=0).unwrap();let ia=u.iter().position(|&d|d!=0).unwrap();let ib=v.iter().position(|&d|d!=0).unwrap();
        let plane=if n[a]>0{hi[a]}else{lo[a]};
        let contact=if n[a]>0{plane==1.0}else{plane==0.0};
        let mut rects=vec![[lo[ia],lo[ib],hi[ia],hi[ib]]];
        if contact{
            let nb=pad.get(x+n[0],y+n[1],z+n[2]);
            if nb.is_solid(){
                let (nl,nh)=nb.shape().unwrap_or(([0.;3],[1.;3]));
                let touches=if n[a]>0{nl[a]==0.0}else{nh[a]==1.0};
                if touches{
                    let ix0=lo[ia].max(nl[ia]);let iy0=lo[ib].max(nl[ib]);let ix1=hi[ia].min(nh[ia]);let iy1=hi[ib].min(nh[ib]);
                    if ix0<ix1&&iy0<iy1{
                        rects=vec![[lo[ia],lo[ib],ix0,hi[ib]],[ix1,lo[ib],hi[ia],hi[ib]],[ix0,lo[ib],ix1,iy0],[ix0,iy1,ix1,hi[ib]]];
                    }
                }
            }
        }
        let sky=pad.sky(x+n[0],y+n[1],z+n[2]).max(pad.block_light(x+n[0],y+n[1],z+n[2]));
        for [u0,v0,u1,v1] in rects{
            if u1-u0<0.0001||v1-v0<0.0001{continue;}
            let base=buf.pos.len() as u32;
            for (cu,cv) in CORNERS{
                let uu=if cu==0{u0}else{u1};let vv=if cv==0{v0}else{v1};
                let mut p=[0.;3]; p[a]=cell[a] as f32+plane;p[ia]=cell[ia] as f32+uu;p[ib]=cell[ib] as f32+vv;
                let (tx,ty)=if *face==Face::Side{if u[1]==1{(vv,1.-uu)}else{(uu,1.-vv)}}else{(uu,vv)};
                let light=shade*sky.max(0.35);
                buf.pos.push(p);buf.nor.push([n[0] as f32,n[1] as f32,n[2] as f32]);buf.uv.push(tile_uv(b.tile(*face),tx,ty));buf.col.push([light,light,light,1.]);
            }
            buf.idx.extend([base,base+1,base+2,base,base+2,base+3]);
        }
    }
}

pub fn mesh_padded(pad: &Padded) -> MeshPair {
    let mut solid = Buf::new();
    let mut water = Buf::new();
    merge_water_tops(pad,&mut water);

    for y in 0..pad.occupied_height {
        for z in 0..CS {
            for x in 0..CS {
                let b = pad.get(x, y, z);
                if b == Block::Air {
                    continue;
                }
                if b.is_item(){continue;}
                if let Some((lo,hi))=b.shape(){append_shape(&mut solid,pad,b,x,y,z,lo,hi);continue;}
                if b.is_crop(){append_plant(&mut solid,b,x,y,z);continue;}
                if b.is_aquatic_plant(){append_plant(&mut solid,b,x,y,z);}
                append_surface_detail(&mut solid,pad,b,x,y,z);
                let is_water = b.is_water();
                let mut block_shade=None;
                let shade_for_block=||if matches!(b,Block::Grass|Block::Leaves|Block::PineLeaves|Block::BirchLeaves|Block::Moss|Block::Stone|Block::Sand) {
                    0.94+0.06*hash2(x+pad.origin.x,z+pad.origin.y,971)
                }else{1.0};
                for (n, u, v, face, shade) in FACES.iter() {
                    if is_water && *face==Face::Top {continue;}
                    let nb = pad.get(x + n[0], y + n[1], z + n[2]);
                    let visible = if is_water { nb == Block::Air } else { !nb.is_full_solid() };
                    if !visible {
                        continue;
                    }
                    let buf = if is_water { &mut water } else { &mut solid };
                    let tile = b.tile(*face);
                    let base = buf.pos.len() as u32;
                    let (ax, ay, az) = (x + n[0], y + n[1], z + n[2]);
                    let sky = pad.sky(ax, ay, az).max(pad.block_light(ax,ay,az));
                    let mut aos = [1.0f32; 4];
                    for (k, (cu, cv)) in CORNERS.iter().enumerate() {
                        let mut p = [0.0f32; 3];
                        for a in 0..3 {
                            p[a] = (match a {
                                0 => x,
                                1 => y,
                                _ => z,
                            } + n[a].max(0)
                                + cu * u[a]
                                + cv * v[a]) as f32;
                        }
                        if is_water && !pad.get(x, y+1, z).is_water() && p[1] > y as f32 + 0.5 {
                            p[1]=y as f32+liquid_corner(pad,p[0] as i32,y,p[2] as i32);
                        }
                        if !is_water {
                            let su = if *cu == 1 { 1 } else { -1 };
                            let sv = if *cv == 1 { 1 } else { -1 };
                            let s1 = pad
                                .get(ax + su * u[0], ay + su * u[1], az + su * u[2])
                                .is_solid();
                            let s2 = pad
                                .get(ax + sv * v[0], ay + sv * v[1], az + sv * v[2])
                                .is_solid();
                            let cr = pad
                                .get(
                                    ax + su * u[0] + sv * v[0],
                                    ay + su * u[1] + sv * v[1],
                                    az + su * u[2] + sv * v[2],
                                )
                                .is_solid();
                            let level = if s1 && s2 {
                                0
                            } else {
                                3 - (s1 as usize + s2 as usize + cr as usize)
                            };
                            aos[k] = AO_LEVELS[level];
                        }
                        let (tx, ty) = face_uv(*face, u, *cu, *cv);
                        buf.pos.push(p);
                        buf.nor.push([n[0] as f32, n[1] as f32, n[2] as f32]);
                        buf.uv.push(if is_water {
                            // Chunk width is a multiple of the repeat period, so seams align.
                            if n[0]!=0 {[p[2]*0.25,p[1]*0.25]}else if n[2]!=0 {[p[0]*0.25,p[1]*0.25]}else{[p[0]*0.25,p[2]*0.25]}
                        }else{let (u,v)=natural_uv(b,*face,x+pad.origin.x,z+pad.origin.y,(tx,ty));tile_uv(tile,u,v)});
                        let l = if is_water {0.82+0.18*shade} else if b.is_luminous() {1.0} else {shade * aos[k] * sky};
                        // Baked, static depth attenuation for immersed surfaces.
                        if is_water {let tint=water_vertex_tint(pad,p[0] as i32,y,p[2] as i32);buf.col.push([tint[0]*l,tint[1]*l,tint[2]*l,1.0]);}
                        else if nb.is_water() {
                            let depth=(pad.sea-y).max(0) as f32;
                            let k=if b.is_luminous(){1.0}else{if pad.sea>=DEEPWATER_SEA{(1.0-depth*0.014).max(0.32)}else{(1.0-depth*0.023).max(0.48)}};
                            buf.col.push([l*k*0.65,l*k*0.86,l*k,1.0]);
                        }else{
                            // Small, deterministic shade variation breaks tiled repetition.
                            // A mild warm top / cool side fill creates more natural block depth.
                            let k=*block_shade.get_or_insert_with(shade_for_block);
                            let (r,g,bl)=if is_water||b.is_luminous(){(1.0,1.0,1.0)}
                                else if *face==Face::Top{(1.0,0.98,0.94)}else{(0.93,0.97,1.0)};
                            buf.col.push([l*k*r,l*k*g,l*k*bl,1.0]);
                        }
                    }
                    if aos[0] + aos[2] > aos[1] + aos[3] {
                        buf.idx
                            .extend([base, base + 1, base + 2, base, base + 2, base + 3]);
                    } else {
                        buf.idx
                            .extend([base + 1, base + 2, base + 3, base + 1, base + 3, base]);
                    }
                }
            }
        }
    }
    (solid.into_mesh(), water.into_mesh())
}

/// A unit cube centred on the origin with the block's textures, for the held item.
pub fn block_cube_mesh(block: Block) -> Mesh {
    let mut buf = Buf::new();
    for (n, u, v, face, shade) in FACES.iter() {
        let tile = block.tile(*face);
        let base = buf.pos.len() as u32;
        for (cu, cv) in CORNERS.iter() {
            let mut p = [0.0f32; 3];
            for a in 0..3 {
                p[a] = (n[a].max(0) + cu * u[a] + cv * v[a]) as f32 - 0.5;
            }
            let (tx, ty) = face_uv(*face, u, *cu, *cv);
            buf.pos.push(p);
            buf.nor.push([n[0] as f32, n[1] as f32, n[2] as f32]);
            buf.uv.push(tile_uv(tile, tx, ty));
            buf.col.push([*shade, *shade, *shade, 1.0]);
        }
        buf.idx
            .extend([base, base + 1, base + 2, base, base + 2, base + 3]);
    }
    buf.into_mesh().expect("cube has faces")
}

// ---------------------------------------------------------------- raycast

/// Ray versus an actual axis-aligned partial block, not the enclosing voxel.
fn ray_shape(origin:Vec3,dir:Vec3,cell:IVec3,lo:[f32;3],hi:[f32;3])->Option<(f32,IVec3)>{
    let o=origin-cell.as_vec3();let mut entry=0.0f32;let mut exit=f32::INFINITY;let mut face=IVec3::ZERO;
    for a in 0..3{
        if dir[a].abs()<1e-8{if o[a]<lo[a]||o[a]>hi[a]{return None;}continue;}
        let a0=(lo[a]-o[a])/dir[a];let a1=(hi[a]-o[a])/dir[a];
        let near=a0.min(a1);let far=a0.max(a1);
        if near>entry{entry=near;face=IVec3::ZERO;face[a]=if dir[a]>0.{-1}else{1};}
        exit=exit.min(far);
        if exit<entry{return None;}
    }
    Some((entry,face))
}
/// Voxel traversal (Amanatides & Woo). Returns the hit block and the face normal.
pub fn raycast(world:&VoxelWorld,origin:Vec3,dir:Vec3,max_dist:f32)->Option<(IVec3,IVec3)>{
    raycast_liquids(world,origin,dir,max_dist,false)
}
pub fn raycast_liquids(world: &VoxelWorld, origin: Vec3, dir: Vec3, max_dist: f32,liquids:bool) -> Option<(IVec3, IVec3)> {
    if !origin.is_finite() || !dir.is_finite() || dir.length_squared()<1e-12 {return None;}
    let dir=dir.normalize();
    let mut cell = origin.floor().as_ivec3();
    let step = IVec3::new(
        if dir.x >= 0.0 { 1 } else { -1 },
        if dir.y >= 0.0 { 1 } else { -1 },
        if dir.z >= 0.0 { 1 } else { -1 },
    );
    let inv = Vec3::new(
        if dir.x != 0.0 { 1.0 / dir.x.abs() } else { f32::INFINITY },
        if dir.y != 0.0 { 1.0 / dir.y.abs() } else { f32::INFINITY },
        if dir.z != 0.0 { 1.0 / dir.z.abs() } else { f32::INFINITY },
    );
    let next = |o: f32, c: i32, s: i32| if s > 0 { (c + 1) as f32 - o } else { o - c as f32 };
    let mut t_max = Vec3::new(
        if dir.x==0.0 {f32::INFINITY}else{next(origin.x, cell.x, step.x) * inv.x},
        if dir.y==0.0 {f32::INFINITY}else{next(origin.y, cell.y, step.y) * inv.y},
        if dir.z==0.0 {f32::INFINITY}else{next(origin.z, cell.z, step.z) * inv.z},
    );
    let mut normal = IVec3::ZERO;
    let mut t = 0.0;
    while t <= max_dist {
        let b = world.get(cell);
        if let Some((lo,hi))=b.shape(){
            if let Some((distance,face))=ray_shape(origin,dir,cell,lo,hi){
                if distance<=max_dist&&distance>=t-0.0001{return Some((cell,face));}
            }
        }else if b.is_solid() || b.is_aquatic_plant() || b.is_crop() || (liquids && b.is_water()) {
            return Some((cell, normal));
        }
        if t_max.x < t_max.y && t_max.x < t_max.z {
            cell.x += step.x;
            t = t_max.x;
            t_max.x += inv.x;
            normal = IVec3::new(-step.x, 0, 0);
        } else if t_max.y < t_max.z {
            cell.y += step.y;
            t = t_max.y;
            t_max.y += inv.y;
            normal = IVec3::new(0, -step.y, 0);
        } else {
            cell.z += step.z;
            t = t_max.z;
            t_max.z += inv.z;
            normal = IVec3::new(0, 0, -step.z);
        }
    }
    None
}

// ---------------------------------------------------------------- streaming

#[derive(Component)]
pub struct ChunkTag;

fn spawn_chunk_entities(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    atlas: &Atlas,
    c: IVec2,
    result: MeshPair,
) -> Vec<Entity> {
    let (solid, water) = result;
    let tf = Transform::from_xyz((c.x * CS) as f32, 0.0, (c.y * CS) as f32);
    let mut ents = Vec::new();
    if let Some(m) = solid {
        ents.push(
            commands
                .spawn((Mesh3d(meshes.add(m)), MeshMaterial3d(atlas.solid.clone()), tf, ChunkTag))
                .id(),
        );
    }
    if let Some(m) = water {
        ents.push(
            commands
                .spawn((Mesh3d(meshes.add(m)), MeshMaterial3d(atlas.water.clone()), tf, ChunkTag))
                .id(),
        );
    }
    ents
}

fn neighbours_ready(world: &VoxelWorld, c: IVec2) -> bool {
    (-1..=1).all(|dx| (-1..=1).all(|dz| world.chunks.contains_key(&(c + IVec2::new(dx, dz)))))
}

fn request_mesh(world: &VoxelWorld, streaming: &mut Streaming, c: IVec2) {
    let pad = Padded::build(world, c);
    let task = AsyncComputeTaskPool::get().spawn(async move { mesh_padded(&pad) });
    // Replacing an in-flight task cancels the stale one.
    streaming.mesh.insert(c, task);
}

pub fn stream_chunks(
    mut commands: Commands,
    mut world: ResMut<VoxelWorld>,
    mut meshes: ResMut<Assets<Mesh>>,
    atlas: Res<Atlas>,
    mut loaded: ResMut<LoadedChunks>,
    mut dirty: ResMut<DirtyChunks>,
    mut st: ResMut<Streaming>,
    dist: Res<RenderDist>,
    player: Query<&Transform, With<Player>>,
) {
    let Ok(pt) = player.get_single() else { return; };
    let pc = IVec2::new(
        (pt.translation.x.floor() as i32).div_euclid(CS),
        (pt.translation.z.floor() as i32).div_euclid(CS),
    );
    let r = dist.0;
    let pool = AsyncComputeTaskPool::get();

    st.gen.retain(|c,_|(*c-pc).length_squared()<=(r+4)*(r+4));
    st.mesh.retain(|c,_|(*c-pc).length_squared()<=(r+3)*(r+3));
    // 1. Collect finished terrain generation.
    let keys: Vec<IVec2> = st.gen.keys().cloned().collect();
    for c in keys {
        let done = st.gen.get_mut(&c).and_then(|t| block_on(future::poll_once(t)));
        if let Some(data) = done {
            st.gen.remove(&c);
            // Reapply the latest edit map in case a generation snapshot predated a block edit.
            let mut data=data;
            if let Some(edits)=world.edits.get(&c) { for (p,b) in edits { if (0..world.height_limit()).contains(&p.y) { data[idx(p.x.rem_euclid(CS),p.y,p.z.rem_euclid(CS))]=*b; } } }
            world.chunks.insert(c, data);
            world.resume_fluid(c);
        }
    }

    // 2. Start generating missing terrain one ring beyond what we draw, nearest first.
    if st.gen.len() < MAX_GEN_INFLIGHT {
        let mut want = Vec::new();
        for dx in -(r + 1)..=(r + 1) {
            for dz in -(r + 1)..=(r + 1) {
                let c = pc + IVec2::new(dx, dz);
                if !world.chunks.contains_key(&c) && !st.gen.contains_key(&c) {
                    want.push(c);
                }
            }
        }
        want.sort_by_key(|c| (*c - pc).length_squared());
        for c in want {
            if st.gen.len() >= MAX_GEN_INFLIGHT {
                break;
            }
            let seed = world.seed;
            let generator=world.generator;
            let edits = world.edits.get(&c).cloned();
            let task = pool.spawn(async move { generate_chunk(seed, c, edits,generator) });
            st.gen.insert(c, task);
        }
    }

    // 3. Edited chunks get a fresh mesh; the old one stays visible until it is ready.
    // A dirty chunk keeps its existing mesh visible. Never replace an in-flight job
    // or drop an edit just because the neighbours or job budget are not ready.
    let mut dirty_list: Vec<IVec2> = dirty.0.iter().copied().collect();
    dirty_list.sort_by_key(|c| (*c-pc).length_squared());
    for c in dirty_list {
        if !loaded.0.contains_key(&c) && !st.mesh.contains_key(&c) {
            dirty.0.remove(&c); continue;
        }
        if st.mesh.len() >= MAX_MESH_INFLIGHT {break;}
        if !st.mesh.contains_key(&c) && neighbours_ready(&world,c) {
            request_mesh(&world,&mut st,c);
            dirty.0.remove(&c);
        }
    }

    // 4. Start meshing newly available chunks, nearest first.
    if st.mesh.len() < MAX_MESH_INFLIGHT {
        let mut todo = Vec::new();
        for dx in -r..=r {
            for dz in -r..=r {
                if dx * dx + dz * dz > r * r + r {
                    continue;
                }
                let c = pc + IVec2::new(dx, dz);
                if !loaded.0.contains_key(&c) && !st.mesh.contains_key(&c) && neighbours_ready(&world, c) {
                    todo.push(c);
                }
            }
        }
        todo.sort_by_key(|c| (*c - pc).length_squared());
        for c in todo {
            if st.mesh.len() >= MAX_MESH_INFLIGHT {
                break;
            }
            request_mesh(&world, &mut st, c);
        }
    }

    // 5. Apply finished meshes (a couple per frame keeps uploads smooth).
    let mut keys: Vec<IVec2> = st.mesh.keys().cloned().collect();
    keys.sort_by_key(|c|((*c-pc).length_squared(),c.x,c.y));
    let mut applied = 0;
    for c in keys {
        if applied >= MAX_APPLY_PER_FRAME {
            break;
        }
        let done = st.mesh.get_mut(&c).and_then(|t| block_on(future::poll_once(t)));
        let Some(result) = done else { continue; };
        st.mesh.remove(&c);
        // An edit happened after the snapshot was taken. Keep the old visible mesh;
        // stage 3 will queue a fresh snapshot on the next update.
        if dirty.0.contains(&c) {continue;}
        applied += 1;
        if (c - pc).length_squared() > (r + 2) * (r + 2) {
            continue;
        }
        if let Some(old) = loaded.0.remove(&c) {
            for e in old {
                commands.entity(e).despawn();
            }
        }
        let ents = spawn_chunk_entities(&mut commands, &mut meshes, &atlas, c, result);
        loaded.0.insert(c, ents);
    }

    // 6. Unload far chunks and free their data to keep memory bounded.
    let far: Vec<IVec2> = loaded
        .0
        .keys()
        .filter(|c| (**c - pc).length_squared() > (r + 2) * (r + 2))
        .cloned()
        .collect();
    for c in far {
        if let Some(ents) = loaded.0.remove(&c) {
            for e in ents {
                commands.entity(e).despawn();
            }
        }
        st.mesh.remove(&c);
    }
    let stale: Vec<IVec2> = world
        .chunks
        .keys()
        .filter(|c| (**c - pc).length_squared() > (r + 4) * (r + 4))
        .cloned()
        .collect();
    for c in stale {
        world.chunks.remove(&c);
    }
}

pub fn tick_fluid(time:Res<Time>,mut world:ResMut<VoxelWorld>,mut dirty:ResMut<DirtyChunks>,mut timer:Local<f32>){
    if world.generator<5||world.fluid_queue.is_empty(){return;}
    *timer+=time.delta_secs().min(0.1);
    if *timer>=0.15{*timer=0.0;dirty.0.extend(world.fluid_step(128));}
}

/// Lowers or raises the view distance to keep the frame rate smooth on slower phones.
pub fn adapt_render_distance(
    time: Res<Time>,
    mut dist: ResMut<RenderDist>,
    mut state: Local<(f32, f32, f32)>,
) {
    let dt = time.delta_secs().max(0.0001);
    // state: (smoothed fps, seconds since last change, seconds accumulated)
    state.0 = if state.0 == 0.0 { 1.0 / dt } else { state.0 * 0.97 + (1.0 / dt) * 0.03 };
    state.1 += dt;
    if state.1 < 4.0 || time.elapsed_secs() < 8.0 {
        return;
    }
    if state.0 < 32.0 && dist.0 > MIN_RENDER_DIST {
        dist.0 -= 1;
        state.1 = 0.0;
    } else if state.0 > 57.0 && state.1 > 12.0 && dist.0 < MAX_RENDER_DIST {
        dist.0 += 1;
        state.1 = 0.0;
    }
}


#[cfg(test)]
mod generation_tests {
 use super::*;
 #[test] fn oceans_and_land_are_deterministic(){
   let noise=OpenSimplex::new(20260);
   let mut ocean=0;let mut land=0;
   for x in (-2048..=2048).step_by(64){for z in (-2048..=2048).step_by(64){
      let h=world_height(&noise,x,z,1);
      if h<SEA-4{ocean+=1;} if h>SEA+1{land+=1;}
      assert!((4..HEIGHT-9).contains(&h));
   }}
   assert!(ocean>100 && land>100);
   let c=IVec2::new(-3,7);
   assert_eq!(generate_chunk(9,c,None,1),generate_chunk(9,c,None,1));
 }
 #[test] fn legacy_height_is_unchanged(){
   let n=OpenSimplex::new(11);for x in -25..25 {assert_eq!(world_height(&n,x,12,0),column_height(&n,x,12));}
 }
 #[test] fn newest_edits_are_preserved(){let mut e=HashMap::new();e.insert(IVec3::new(-1,25,-1),Block::Lantern);
   let c=generate_chunk(31,IVec2::new(-1,-1),Some(e),1);assert_eq!(c[idx(15,25,15)],Block::Lantern);
 }
}

#[cfg(test)]
mod tides_tests {
    use super::*;
    #[test]
    fn legacy_generators_never_emit_tides_blocks() {
        for generator in [0,1] {
            for c in [IVec2::ZERO,IVec2::new(-6,9),IVec2::new(15,-12)] {
                let first=generate_chunk(20260,c,None,generator);
                assert!(first.iter().all(|b|(*b as u8)<39));
                assert_eq!(first,generate_chunk(20260,c,None,generator));
            }
        }
    }
    #[test]
    fn tides_has_five_ocean_habitats_and_procedural_vegetation() {
        let noise=OpenSimplex::new(20260);
        let mut samples:[Option<IVec2>;5]=[None;5];
        for x in (-3000..=3000).step_by(24) {for z in (-3000..=3000).step_by(24) {
            let h=world_height(&noise,x,z,2);
            let index=match world_biome(&noise,x,z,h,2) {
                Biome::Reef=>0,Biome::KelpForest=>1,Biome::Abyss=>2,Biome::PolarSea=>3,Biome::SandShelf=>4,_=>continue,
            };
            if samples[index].is_none(){samples[index]=Some(IVec2::new(x.div_euclid(CS),z.div_euclid(CS)));}
        }}
        assert!(samples.iter().all(Option::is_some));
        for c in samples.into_iter().flatten(){
            let data=generate_chunk(20260,c,None,2);
            assert_eq!(data,generate_chunk(20260,c,None,2));
            assert!(data.iter().any(|b|b.is_water()));
        }
        let world=VoxelWorld::new(20260,2);
        assert!(world.find_reef_start().is_some());
        let pos=world.find_spawn();assert!(pos.y>SEA as f32);
    }
    #[test]
    fn waterlogged_harvest_and_raycast_at_integer_boundary() {
        let mut world=VoxelWorld::new(42,2);
        world.chunks.insert(IVec2::ZERO,vec![Block::Air;(CS*CS*HEIGHT) as usize]);
        world.set_block(IVec3::new(4,10,7),Block::Kelp);
        world.set_block(IVec3::new(4,11,7),Block::Water);
        assert!(world.submerged(Vec3::new(4.5,10.95,7.5)));
        assert!(!world.submerged(Vec3::new(4.5,11.95,7.5)));
        assert!(!world.solid_for_physics(IVec3::new(4,10,7)));
        assert_eq!(world.replacement_after_break(IVec3::new(4,10,7)),Block::Water);
        let (hit,_)=raycast(&world,Vec3::new(4.0,10.5,3.5),Vec3::Z,6.0).unwrap();
        assert_eq!(hit,IVec3::new(4,10,7));
        assert!(raycast(&world,Vec3::ZERO,Vec3::ZERO,6.0).is_none());
        let p=Padded::build(&world,IVec2::ZERO);
        let(solid,water)=mesh_padded(&p);assert!(solid.is_some()&&water.is_some());
    }
    #[test]
    fn flat_water_top_is_one_quad_not_256() {
        let mut w=VoxelWorld::new(1,2);
        let mut data=vec![Block::Air;(CS*HEIGHT*CS) as usize];
        for z in 0..CS{for x in 0..CS{data[idx(x,SEA,z)]=Block::Water;}}
        w.chunks.insert(IVec2::ZERO,data);
        let p=Padded::build(&w,IVec2::ZERO);let mut b=Buf::new();merge_water_tops(&p,&mut b);
        assert_eq!(b.pos.len(),4);assert_eq!(b.idx.len(),6);
        assert_eq!(b.uv,vec![[0.,0.],[0.,4.],[4.,4.],[4.,0.]]);
    }
    #[test]
    fn water_color_matches_on_shared_chunk_edge(){
        let mut w=VoxelWorld::new(1,2);
        for c in [IVec2::ZERO,IVec2::X]{
            let mut data=vec![Block::Air;(CS*HEIGHT*CS) as usize];
            for z in 0..CS{for x in 0..CS {data[idx(x,SEA-3,z)]=Block::Stone;data[idx(x,SEA,z)]=Block::Water;}}
            w.chunks.insert(c,data);
        }
        let a=Padded::build(&w,IVec2::ZERO);let b=Padded::build(&w,IVec2::X);
        assert_eq!(water_vertex_tint(&a,CS,SEA,5),water_vertex_tint(&b,0,SEA,5));
        for x in -20..20{let (u,v)=natural_uv(Block::Grass,Face::Top,x,3,(0.,1.));assert!((0.0..=1.0).contains(&u)&&(0.0..=1.0).contains(&v));}
    }
    #[test]
    fn surface_accents_are_deterministic_and_removed_when_covered(){
        let mut w=VoxelWorld::new(1,3);
        let mut data=vec![Block::Air;(CS*HEIGHT*CS) as usize];
        for z in 0..CS{for x in 0..CS{data[idx(x,SEA+4,z)]=Block::Grass;}}
        w.chunks.insert(IVec2::ZERO,data);
        let pad=Padded::build(&w,IVec2::ZERO);
        let y=SEA+4;
        let (x,z)=(0..CS).flat_map(|z|(0..CS).map(move |x|(x,z))).find(|&(x,z)|detail_kind(&pad,Block::Grass,x,y,z)>0).unwrap();
        let mut buf=Buf::new();
        append_surface_detail(&mut buf,&pad,Block::Grass,x,y,z);
        assert!(!buf.pos.is_empty()&&buf.idx.len()<=90);
        assert_eq!(w.get(IVec3::new(x,y+1,z)),Block::Air);
        let next=Padded::build(&w,IVec2::ZERO);
        assert_eq!(detail_kind(&pad,Block::Grass,x,y,z),detail_kind(&next,Block::Grass,x,y,z));
        w.set_block(IVec3::new(x,y+1,z),Block::Stone);
        let covered=Padded::build(&w,IVec2::ZERO);
        assert_eq!(detail_kind(&covered,Block::Grass,x,y,z),0);
    }
    #[test]
    fn aquatic_edits_survive_regeneration_on_negative_chunk_boundary(){
        let pos=IVec3::new(-16,19,-17);let c=chunk_of(pos);
        let mut edits=HashMap::new();edits.insert(pos,Block::SeaLamp);
        let data=generate_chunk(20260,c,Some(edits),2);
        assert_eq!(data[idx(pos.x.rem_euclid(CS),pos.y,pos.z.rem_euclid(CS))],Block::SeaLamp);
    }
}

#[cfg(test)]
mod depths_tests {
    use super::*;
    #[test]
    fn currents_respect_water_barriers_and_range() {
        let mut w=VoxelWorld::new(5,3);
        w.chunks.insert(IVec2::ZERO,vec![Block::Air;(CS*CS*HEIGHT) as usize]);
        let bottom=IVec3::new(7,5,7);
        for dy in 1..=10 {w.set_block(bottom+IVec3::Y*dy,Block::Water);}
        let near=(bottom+IVec3::Y*4).as_vec3()+Vec3::splat(0.5);
        w.set_block(bottom,Block::VentStone);
        assert_eq!(w.vertical_current(near),2.4);
        assert_eq!(w.vertical_current((bottom+IVec3::Y*9).as_vec3()+Vec3::splat(0.5)),0.0);
        w.set_block(bottom,Block::Sinkwell);assert_eq!(w.vertical_current(near),-2.4);
        w.set_block(bottom+IVec3::Y*2,Block::Stone);assert_eq!(w.vertical_current(near),0.0);
        w.set_block(bottom+IVec3::Y*2,Block::Air);assert_eq!(w.vertical_current(near),0.0);
    }
    #[test]
    fn depth_cache_is_new_and_persistent() {
        let seed=20260;let noise=OpenSimplex::new(seed);
        let site=(-20..=20).flat_map(|x|(-20..=20).map(move |z|(x,z)))
            .find_map(|(x,z)|marine_site(seed,&noise,x,z,3)).expect("marine site");
        let p=cache_cell(site);let c=chunk_of(p);
        let mut w=VoxelWorld::new(seed,3);w.ensure_chunk(c);
        assert_eq!(w.get(p),Block::SalvageCache);
        assert_eq!(w.nearest_cache(p.as_vec3()),Some(p));
        assert_ne!(generate_chunk(seed,c,None,2)[idx(p.x.rem_euclid(CS),p.y,p.z.rem_euclid(CS))],Block::SalvageCache);
        w.set_block(p,Block::Water);w.chunks.remove(&c);w.ensure_chunk(c);
        assert_eq!(w.get(p),Block::Water);
        assert_ne!(w.nearest_cache(p.as_vec3()),Some(p));
    }
}

#[cfg(test)]
mod archipelago_tests {
    use super::*;
    #[test]
    fn island_edition_is_deterministic_and_differs_from_depths(){
        let noise=OpenSimplex::new(20260);
        let mut differences=0;let mut new_coasts=0;
        for z in (-500..500).step_by(8){for x in (-500..500).step_by(8){
            let old=world_height(&noise,x,z,3);let new=world_height(&noise,x,z,4);
            if old!=new{differences+=1;}
            if old<SEA && new>SEA{new_coasts+=1;}
            assert!((4..=HEIGHT-10).contains(&new));
        }}
        assert!(differences>100&&new_coasts>0);
        let c=IVec2::new(-4,7);
        assert_eq!(generate_chunk(20260,c,None,4),generate_chunk(20260,c,None,4));
    }
}

#[cfg(test)]
mod expanse_tests {
    use super::*;
    #[test] fn expanse_has_continents_rivers_deep_water_and_highlands() {
        let n=OpenSimplex::new(20260);let(mut dry,mut ocean,mut rivers,mut high)=(0,0,0,0);
        for x in (-2000..=2000).step_by(32){for z in (-2000..=2000).step_by(32){
            let h=world_height(&n,x,z,5);
            if h>EXPANSE_SEA+1{dry+=1;} if h<EXPANSE_SEA-20{ocean+=1;}
            if h>90{high+=1;} if world_biome(&n,x,z,h,5)==Biome::River{rivers+=1;}
            assert!((4..EXPANSE_HEIGHT-10).contains(&h));
        }}
        assert!(dry>100&&ocean>100&&high>10&&rivers>10,"land={dry} ocean={ocean} high={high} rivers={rivers}");
        let c=IVec2::new(-4,7);
        let a=generate_chunk(20260,c,None,5);
        assert_eq!(a.len(),(CS*CS*EXPANSE_HEIGHT) as usize);
        assert_eq!(a,generate_chunk(20260,c,None,5));
        assert_eq!(generate_chunk(20260,c,None,4).len(),(CS*CS*HEIGHT) as usize);
    }
    #[test]fn edits_and_light_cross_chunk_seams_above_old_ceiling(){
        let mut w=VoxelWorld::new(4,5);
        for z in -1..=1{for x in -1..=2{w.chunks.insert(IVec2::new(x,z),vec![Block::Air;(CS*CS*EXPANSE_HEIGHT) as usize]);}}
        let p=IVec3::new(14,120,8);
        let dirty=w.set_block(p,Block::BeaconStone);assert!(dirty.contains(&IVec2::X));
        let a=Padded::build(&w,IVec2::ZERO);let b=Padded::build(&w,IVec2::X);
        assert!(a.block_light(16,120,8)>0.5);assert_eq!(a.block_light(16,120,8),b.block_light(0,120,8));
        w.set_block(p,Block::Air);
        assert_eq!(Padded::build(&w,IVec2::X).block_light(0,120,8),0.0);
        let q=IVec3::new(18,170,8);w.set_block(q,Block::Stone);assert_eq!(w.get(q),Block::Stone);
        w.chunks.remove(&IVec2::X);w.ensure_chunk(IVec2::X);assert_eq!(w.get(q),Block::Stone);
    }
    #[test] fn cave_fields_create_voids_but_leave_bedrock_intact(){
        let n=OpenSimplex::new(153);let mut holes=0;
        for y in 4..70{for x in -16..16{for z in -16..16{if expanse_cave(&n,x,y,z,80){holes+=1;}}}}
        assert!(holes>100);assert!(!expanse_cave(&n,0,0,0,80));
    }
}

#[cfg(test)]
mod estuary_tests{
    use super::*;
    fn basin()->VoxelWorld{
        let mut w=VoxelWorld::new(77,5);
        for c in [IVec2::ZERO,IVec2::X]{
            let mut data=vec![Block::Air;(CS*CS*EXPANSE_HEIGHT) as usize];
            for z in 0..CS{for x in 0..CS{data[idx(x,40,z)]=Block::Stone;}}
            w.chunks.insert(c,data);
        }
        w
    }
    fn settle(w:&mut VoxelWorld){for _ in 0..500{if w.fluid_queue.is_empty(){return;}w.fluid_step(128);}assert!(w.fluid_queue.is_empty(),"flow queue did not converge");}
    #[test]fn flow_spreads_across_chunk_seam_and_recedes_after_source_removed(){
        let mut w=basin();let p=IVec3::new(15,41,8);
        w.set_block(p,Block::Water);settle(&mut w);
        assert_eq!(w.get(p+IVec3::X),Block::Flow1);
        assert_eq!(w.get(p+IVec3::X*7),Block::Flow7);
        assert_eq!(w.get(p+IVec3::X*8),Block::Air);
        let a=Padded::build(&w,IVec2::ZERO);let b=Padded::build(&w,IVec2::X);
        assert_eq!(liquid_corner(&a,16,41,8),liquid_corner(&b,0,41,8));
        assert!(w.get(p+IVec3::X*7).liquid_height()<w.get(p).liquid_height());
        let state=w.all_edits();assert!(state.iter().any(|(_,id)|*id>=116));
        w.set_block(p,Block::Air);settle(&mut w);
        assert_eq!(w.get(p+IVec3::X*7),Block::Air);
        assert_eq!(w.get(p),Block::Air);
    }
    #[test]fn waterfall_falls_then_spreads_and_gravel_drops_on_support(){
        let mut w=basin();let p=IVec3::new(8,45,8);
        w.set_block(p,Block::Water);settle(&mut w);
        assert_eq!(w.get(p-IVec3::Y),Block::FallingWater);
        assert_eq!(w.get(IVec3::new(9,41,8)),Block::Flow1);
        assert_eq!(w.get(p+IVec3::X),Block::Air);
        w.set_block(p,Block::Air);settle(&mut w);
        assert_eq!(w.get(p-IVec3::Y),Block::Air);
        let sand=IVec3::new(5,46,3);w.set_block(sand,Block::Gravel);settle(&mut w);
        assert_eq!(w.get(sand),Block::Air);assert_eq!(w.get(IVec3::new(5,41,3)),Block::Gravel);
    }
    #[test]fn fluid_states_are_not_inventory_blocks(){
        for n in 1..=8{
            let b=Block::from_water_level(n);
            assert_eq!(b.water_level(),Some(n));assert!(b.is_water()&&!b.is_solid()&&!b.is_placeable()&&!b.is_breakable());
            assert_eq!(Block::from_u8(b as u8),b);
        }
    }
}


#[cfg(test)]
mod harbor_tests {
    use super::*;
    #[test]
    fn lodges_are_deterministic_and_do_not_change_expanse() {
        let seed=20260;let noise=OpenSimplex::new(seed);
        let (x,z,y,_)=(-32..32).flat_map(|gx|(-32..32).map(move |gz|(gx,gz))).find_map(|(gx,gz)|harbor_site(seed,&noise,gx,gz).filter(|(_,_,_,tower)|!*tower)).expect("frontier lodge");
        let pos=IVec3::new(x,y,z+2);let c=chunk_of(pos);
        let new=generate_chunk(seed,c,None,6);let old=generate_chunk(seed,c,None,5);
        assert_eq!(new,generate_chunk(seed,c,None,6));
        assert_eq!(new[idx(x.rem_euclid(CS),y,(z+2).rem_euclid(CS))],Block::Workbench);
        assert_ne!(new,old);
        let mut edits=HashMap::new();edits.insert(pos,Block::Air);
        assert_eq!(generate_chunk(seed,c,Some(edits),6)[idx(x.rem_euclid(CS),y,(z+2).rem_euclid(CS))],Block::Air);
    }
    #[test]
    fn source_edge_swimming_matches_sloped_mesh() {
        let mut world=VoxelWorld::new(11,6);
        world.chunks.insert(IVec2::ZERO,vec![Block::Air;(CS*CS*EXPANSE_HEIGHT) as usize]);
        world.set_block(IVec3::new(4,60,4),Block::Water);
        world.set_block(IVec3::new(5,60,4),Block::Flow7);
        let pad=Padded::build(&world,IVec2::ZERO);
        let h=liquid_corner(&pad,5,60,4);
        assert!(h<0.875);
        assert!(!world.submerged(Vec3::new(4.99,60.86,4.01)));
        assert!(world.submerged(Vec3::new(4.99,60.2,4.01)));
    }
}

#[cfg(test)]
mod deepwater_tests {
    use super::*;
    #[test]
    fn rift_depth_and_launch(){
        let world=VoxelWorld::new(20260,8);
        let mut max_depth=0; let mut trenches=0;
        for z in (-1600..=1600).step_by(32){for x in (-1600..=1600).step_by(32){
            let depth=world.sea_level()-world.column_height(x,z);
            max_depth=max_depth.max(depth);
            if depth>=100{trenches+=1;}
        }}
        println!("RIFT survey max_depth={max_depth} over_99={trenches}/10201");
        assert!(max_depth>=112 && trenches>10);
        let p=world.find_deep_start().unwrap();
        assert_eq!(p.y,66.);
        assert!(world.column_height(p.x.floor() as i32,p.z.floor() as i32)<=34);
    }
    #[test]
    fn deep_ocean_has_depth_and_preserves_coasts(){
        let n=OpenSimplex::new(20260);
        let mut deep=0;let mut coast=0;
        for z in (-1600..=1600).step_by(32){for x in (-1600..=1600).step_by(32){
            let old=world_height(&n,x,z,6);let h=world_height(&n,x,z,7);
            assert!((3..=208).contains(&h));
            if old>=EXPANSE_SEA{assert_eq!(h,old+24);coast+=1;}
            if DEEPWATER_SEA-h>=64{deep+=1;}
        }}
        assert!(deep>0&&coast>0);
        assert_eq!(height_limit(6),192);assert_eq!(sea_level(6),58);
        assert_eq!(height_limit(7),224);assert_eq!(sea_level(7),82);
    }
    #[test]
    fn underwater_station_contains_oxygen_and_compass_cache(){
        let seed=20260;let n=OpenSimplex::new(seed);
        let site=(-24..=24).flat_map(|x|(-24..=24).map(move|z|(x,z)))
            .find_map(|(x,z)|marine_site(seed,&n,x,z,7).filter(|&(_,_,y,_)|DEEPWATER_SEA-y>=38))
            .expect("deep station");
        let (x,z,y,_)=site;
        let mut w=VoxelWorld::new(seed,7);
        let bell=IVec3::new(x,y+1,z+1);let cache=cache_cell(site);
        w.ensure_chunk(chunk_of(bell));w.ensure_chunk(chunk_of(cache));
        assert_eq!(w.get(bell),Block::AirBell);assert_eq!(w.get(cache),Block::SalvageCache);
        let c=chunk_of(bell);let a=generate_chunk(seed,c,None,7);
        assert_eq!(a.len(),(CS*CS*DEEPWATER_HEIGHT) as usize);
        assert_eq!(a,generate_chunk(seed,c,None,7));
        let dive=w.find_deep_start().expect("deep water near coast");
        assert_eq!(DEEPWATER_SEA as f32-dive.y,32.0);
    }
}

#[cfg(test)]
mod shape_tests{
    use super::*;
    #[test]
    fn rays_pass_over_half_blocks_and_hit_only_actual_faces(){
        let mut world=VoxelWorld::new(1,7);
        world.chunks.insert(IVec2::ZERO,vec![Block::Air;(CS*CS*DEEPWATER_HEIGHT) as usize]);
        let p=IVec3::new(3,10,3);
        world.set_block(p,Block::OakSlab);world.set_block(p+IVec3::X*2,Block::Stone);
        assert_eq!(raycast(&world,Vec3::new(1.5,10.8,3.5),Vec3::X,6.).unwrap().0,p+IVec3::X*2);
        assert_eq!(raycast(&world,Vec3::new(1.5,10.25,3.5),Vec3::X,6.).unwrap(),(p,IVec3::NEG_X));
        assert_eq!(raycast(&world,Vec3::new(3.5,12.,3.5),Vec3::NEG_Y,6.).unwrap(),(p,IVec3::Y));
        let post=p+IVec3::Z;world.set_block(post,Block::TimberPost);
        assert!(raycast(&world,Vec3::new(1.,10.8,4.05),Vec3::X,6.).is_none());
        assert_eq!(raycast(&world,Vec3::new(1.,10.8,4.5),Vec3::X,6.).unwrap().0,post);
    }
    #[test]fn paired_slabs_omit_shared_faces(){
        let mut world=VoxelWorld::new(1,7);
        world.chunks.insert(IVec2::ZERO,vec![Block::Air;(CS*CS*DEEPWATER_HEIGHT) as usize]);
        let p=IVec3::new(4,12,4);world.set_block(p,Block::OakSlab);world.set_block(p+IVec3::X,Block::OakSlab);
        let pad=Padded::build(&world,IVec2::ZERO);
        let (lo,hi)=Block::OakSlab.shape().unwrap();let mut buf=Buf::new();
        append_shape(&mut buf,&pad,Block::OakSlab,4,12,4,lo,hi);
        assert_eq!(buf.pos.len(),20);
        assert!(buf.pos.iter().all(|p|p[1]>=12.&&p[1]<=12.5));
    }
}
