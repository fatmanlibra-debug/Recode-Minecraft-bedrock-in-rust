//! Infinite voxel world: terrain generation, async chunk streaming, meshing, raycasting.

use std::collections::{HashMap, HashSet};

use bevy::asset::RenderAssetUsages;
use bevy::prelude::*;
use bevy::render::mesh::{Indices, PrimitiveTopology};
use bevy::tasks::{block_on, futures_lite::future, AsyncComputeTaskPool, Task};
use noise::{NoiseFn, OpenSimplex};

use crate::blocks::{hash2, tile_uv, Atlas, Block, Face};
use crate::player::Player;

pub const CS: i32 = 16;
pub const HEIGHT: i32 = 64;
pub const SEA: i32 = 22;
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
const MAX_APPLY_PER_FRAME: usize = 2;

fn idx(x: i32, y: i32, z: i32) -> usize {
    ((y * CS + z) * CS + x) as usize
}

#[derive(Resource)]
pub struct RenderDist(pub i32);

#[derive(Resource)]
pub struct VoxelWorld {
    pub seed: u32,
    noise: OpenSimplex,
    pub chunks: HashMap<IVec2, Vec<Block>>,
    pub edits: HashMap<IVec2, HashMap<IVec3, Block>>,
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
enum Biome {
    Plains,
    Forest,
    Desert,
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
) -> Vec<Block> {
    let noise = OpenSimplex::new(seed);
    let mut blocks = vec![Block::Air; (CS * HEIGHT * CS) as usize];
    let ox = c.x * CS;
    let oz = c.y * CS;
    for z in 0..CS {
        for x in 0..CS {
            let wx = ox + x;
            let wz = oz + z;
            let h = column_height(&noise, wx, wz);
            let desert = biome_at(&noise, wx, wz) == Biome::Desert;
            let sandy = h <= SEA + 1 || desert;
            for y in 0..=h.max(SEA) {
                let mut b = if y == 0 {
                    Block::Bedrock
                } else if y > h {
                    Block::Water
                } else if y == h {
                    if sandy {
                        Block::Sand
                    } else if h >= 46 {
                        Block::Snow
                    } else {
                        Block::Grass
                    }
                } else if y >= h - 3 {
                    if sandy {
                        Block::Sand
                    } else {
                        Block::Dirt
                    }
                } else if sandy && y >= h - 7 {
                    Block::Sandstone
                } else if y < 25 && hash2(wx ^ (y << 9), wz + 17, 903) < 0.008 {
                    Block::Copper
                } else if y < 12 && hash2(wx, wz, 904) < 0.32 {
                    Block::Slate
                } else if y < SEA && hash2(wx, wz, 905) < 0.06 && y >= h-7 {
                    Block::Clay
                } else if hash2(wx ^ (y << 9), wz, 901) < 0.010 {
                    Block::Coal
                } else if y < 30 && hash2(wx ^ (y << 9), wz + 5, 902) < 0.005 {
                    Block::Iron
                } else {
                    Block::Stone
                };
                if y > 3 && y < h - 3 {
                    let cave = noise.get([wx as f64 * 0.05, y as f64 * 0.07, wz as f64 * 0.05]);
                    if cave > 0.62 {
                        b = Block::Air;
                    }
                }
                blocks[idx(x, y, z)] = b;
            }
        }
    }
    // Trees: scan a border so trees rooted in neighbouring chunks still overlap us.
    for tz in -2..CS + 2 {
        for tx in -2..CS + 2 {
            let wx = ox + tx;
            let wz = oz + tz;
            let h = column_height(&noise, wx, wz);
            let Some(th) = tree_at(&noise, wx, wz, h) else { continue; };
            let top = h + th;
            for y in h + 1..=top {
                set_local(&mut blocks, tx, y, tz, Block::Log, true);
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
                        set_local(&mut blocks, tx + dx, top + dy, tz + dz, Block::Leaves, false);
                    }
                }
            }
        }
    }
    if let Some(edits) = edits {
        for (p, b) in edits {
            let lx = p.x.rem_euclid(CS);
            let lz = p.z.rem_euclid(CS);
            if p.y >= 0 && p.y < HEIGHT {
                blocks[idx(lx, p.y, lz)] = b;
            }
        }
    }
    blocks
}

fn set_local(blocks: &mut [Block], x: i32, y: i32, z: i32, b: Block, overwrite_leaves: bool) {
    if x < 0 || x >= CS || z < 0 || z >= CS || y < 0 || y >= HEIGHT {
        return;
    }
    let i = idx(x, y, z);
    let cur = blocks[i];
    if cur == Block::Air || (overwrite_leaves && cur == Block::Leaves) {
        blocks[i] = b;
    }
}

impl VoxelWorld {
    pub fn new(seed: u32) -> Self {
        Self {
            seed,
            noise: OpenSimplex::new(seed),
            chunks: HashMap::new(),
            edits: HashMap::new(),
        }
    }

    pub fn add_edit(&mut self, p: IVec3, b: Block) {
        self.edits.entry(chunk_of(p)).or_default().insert(p, b);
    }

    pub fn column_height(&self, wx: i32, wz: i32) -> i32 {
        column_height(&self.noise, wx, wz)
    }

    /// Synchronous generation, only used for the few chunks around the spawn point.
    pub fn ensure_chunk(&mut self, c: IVec2) {
        if !self.chunks.contains_key(&c) {
            let data = generate_chunk(self.seed, c, self.edits.get(&c).cloned());
            self.chunks.insert(c, data);
        }
    }

    pub fn get(&self, p: IVec3) -> Block {
        if p.y < 0 {
            return Block::Bedrock;
        }
        if p.y >= HEIGHT {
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
        if p.y >= HEIGHT {
            return false;
        }
        match self.chunks.get(&chunk_of(p)) {
            Some(chunk) => chunk[idx(p.x.rem_euclid(CS), p.y, p.z.rem_euclid(CS))].is_solid(),
            None => true,
        }
    }

    /// Sets a block and returns every chunk that needs remeshing.
    pub fn set_block(&mut self, p: IVec3, b: Block) -> Vec<IVec2> {
        if p.y < 0 || p.y >= HEIGHT {
            return Vec::new();
        }
        let c = chunk_of(p);
        let Some(chunk) = self.chunks.get_mut(&c) else { return Vec::new(); };
        let lx = p.x.rem_euclid(CS);
        let lz = p.z.rem_euclid(CS);
        chunk[idx(lx, p.y, lz)] = b;
        self.edits.entry(c).or_default().insert(p, b);
        let mut dirty = vec![c];
        if lx <= 1 {
            dirty.push(c + IVec2::new(-1, 0));
        }
        if lx >= CS - 2 {
            dirty.push(c + IVec2::new(1, 0));
        }
        if lz <= 1 {
            dirty.push(c + IVec2::new(0, -1));
        }
        if lz >= CS - 2 {
            dirty.push(c + IVec2::new(0, 1));
        }
        // Ambient occlusion samples diagonal neighbours at chunk corners.
        let dx=if lx<=1 {-1} else if lx>=CS-2 {1} else {0};
        let dz=if lz<=1 {-1} else if lz>=CS-2 {1} else {0};
        if dx!=0 && dz!=0 {dirty.push(c+IVec2::new(dx,dz));}
        dirty
    }

    pub fn find_spawn(&self) -> Vec3 {
        for i in 0..400 {
            let x = i * 6;
            let h = self.column_height(x, 0);
            if h > SEA + 1 {
                return Vec3::new(x as f32 + 0.5, h as f32 + 1.0, 0.5);
            }
        }
        Vec3::new(0.5, (SEA + 4) as f32, 0.5)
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
const PY: usize = (HEIGHT + PAD * 2) as usize;

/// A chunk plus a 2-block border copied from its neighbours, so meshing needs no world access
/// and can run on a worker thread.
pub struct Padded {
    d: Vec<Block>,
    /// Highest solid block of each column (-1 if none); drives skylight.
    top: Vec<i32>,
}

impl Padded {
    pub fn build(world: &VoxelWorld, c: IVec2) -> Self {
        let mut d = vec![Block::Air; PX * PY * PX];
        let mut top = vec![-1i32; PX * PX];
        for pz in 0..PX {
            for px in 0..PX {
                let wx = c.x * CS + px as i32 - PAD;
                let wz = c.y * CS + pz as i32 - PAD;
                let cc = IVec2::new(wx.div_euclid(CS), wz.div_euclid(CS));
                let lx = wx.rem_euclid(CS);
                let lz = wz.rem_euclid(CS);
                if let Some(chunk) = world.chunks.get(&cc) {
                    let mut found = false;
                    for y in (0..HEIGHT).rev() {
                        let b = chunk[idx(lx, y, lz)];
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
        Self { d, top }
    }

    fn i(x: usize, y: usize, z: usize) -> usize {
        (y * PX + z) * PX + x
    }

    fn get(&self, x: i32, y: i32, z: i32) -> Block {
        let (px, py, pz) = (x + PAD, y + PAD, z + PAD);
        if px < 0 || pz < 0 || py < 0 || px >= PX as i32 || pz >= PX as i32 || py >= PY as i32 {
            return Block::Air;
        }
        self.d[Self::i(px as usize, py as usize, pz as usize)]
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

pub fn mesh_padded(pad: &Padded) -> MeshPair {
    let mut solid = Buf::new();
    let mut water = Buf::new();

    for y in 0..HEIGHT {
        for z in 0..CS {
            for x in 0..CS {
                let b = pad.get(x, y, z);
                if b == Block::Air {
                    continue;
                }
                let is_water = b == Block::Water;
                for (n, u, v, face, shade) in FACES.iter() {
                    let nb = pad.get(x + n[0], y + n[1], z + n[2]);
                    let visible = if is_water { nb == Block::Air } else { !nb.is_solid() };
                    if !visible {
                        continue;
                    }
                    let buf = if is_water { &mut water } else { &mut solid };
                    let tile = b.tile(*face);
                    let base = buf.pos.len() as u32;
                    let (ax, ay, az) = (x + n[0], y + n[1], z + n[2]);
                    let sky = pad.sky(ax, ay, az);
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
                        if is_water && pad.get(x, y+1, z) != Block::Water && p[1] > y as f32 + 0.5 {
                            p[1] -= 0.125;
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
                        buf.uv.push(tile_uv(tile, tx, ty));
                        let l = shade * aos[k] * sky;
                        buf.col.push([l, l, l, 1.0]);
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

/// Voxel traversal (Amanatides & Woo). Returns the hit block and the face normal.
pub fn raycast(world: &VoxelWorld, origin: Vec3, dir: Vec3, max_dist: f32) -> Option<(IVec3, IVec3)> {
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
        next(origin.x, cell.x, step.x) * inv.x,
        next(origin.y, cell.y, step.y) * inv.y,
        next(origin.z, cell.z, step.z) * inv.z,
    );
    let mut normal = IVec3::ZERO;
    let mut t = 0.0;
    while t <= max_dist {
        let b = world.get(cell);
        if b.is_solid() {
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

    // 1. Collect finished terrain generation.
    let keys: Vec<IVec2> = st.gen.keys().cloned().collect();
    for c in keys {
        let done = st.gen.get_mut(&c).and_then(|t| block_on(future::poll_once(t)));
        if let Some(data) = done {
            st.gen.remove(&c);
            // Reapply the latest edit map in case a generation snapshot predated a block edit.
            let mut data=data;
            if let Some(edits)=world.edits.get(&c) { for (p,b) in edits { if (0..HEIGHT).contains(&p.y) { data[idx(p.x.rem_euclid(CS),p.y,p.z.rem_euclid(CS))]=*b; } } }
            world.chunks.insert(c, data);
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
            let edits = world.edits.get(&c).cloned();
            let task = pool.spawn(async move { generate_chunk(seed, c, edits) });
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
    let keys: Vec<IVec2> = st.mesh.keys().cloned().collect();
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
