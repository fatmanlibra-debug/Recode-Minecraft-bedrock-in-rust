//! Infinite voxel world: terrain generation, chunk streaming, meshing, raycasting.

use std::collections::{HashMap, HashSet};

use bevy::prelude::*;
use bevy::render::mesh::{Indices, PrimitiveTopology};
use bevy::asset::RenderAssetUsages;
use noise::{NoiseFn, OpenSimplex};

use crate::blocks::{hash2, Atlas, Block, Face, TILE_COUNT};
use crate::player::Player;

pub const CS: i32 = 16;
pub const HEIGHT: i32 = 64;
pub const SEA: i32 = 22;
#[cfg(target_os = "android")]
pub const RENDER_DIST: i32 = 4;
#[cfg(not(target_os = "android"))]
pub const RENDER_DIST: i32 = 6;
// Keep mobile frame times stable; desktop retains the faster streaming budget.
#[cfg(target_os = "android")]
const GEN_BUDGET: usize = 2;
#[cfg(target_os = "android")]
const MESH_BUDGET: usize = 1;
#[cfg(not(target_os = "android"))]
const GEN_BUDGET: usize = 3;
#[cfg(not(target_os = "android"))]
const MESH_BUDGET: usize = 2;

fn idx(x: i32, y: i32, z: i32) -> usize {
    ((y * CS + z) * CS + x) as usize
}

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

pub fn chunk_of(p: IVec3) -> IVec2 {
    IVec2::new(p.x.div_euclid(CS), p.z.div_euclid(CS))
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
        let x = wx as f64;
        let z = wz as f64;
        let n1 = self.noise.get([x * 0.008, z * 0.008]);
        let n2 = self.noise.get([x * 0.03, z * 0.03]);
        let n3 = self.noise.get([x * 0.11, z * 0.11]);
        let m = self.noise.get([x * 0.012 + 100.0, z * 0.012 - 50.0]).max(0.0);
        let h = 24.0 + n1 * 10.0 + n2 * 5.0 + n3 * 1.5 + m * m * 20.0;
        (h.round() as i32).clamp(2, HEIGHT - 10)
    }

    fn tree_at(&self, wx: i32, wz: i32, h: i32) -> Option<i32> {
        if h <= SEA + 1 || h >= 42 {
            return None;
        }
        if hash2(wx, wz, 77) < 0.012 {
            Some(4 + (hash2(wx, wz, 78) * 3.0) as i32)
        } else {
            None
        }
    }

    pub fn ensure_chunk(&mut self, c: IVec2) {
        if !self.chunks.contains_key(&c) {
            let data = self.generate(c);
            self.chunks.insert(c, data);
        }
    }

    fn generate(&self, c: IVec2) -> Vec<Block> {
        let mut blocks = vec![Block::Air; (CS * HEIGHT * CS) as usize];
        let ox = c.x * CS;
        let oz = c.y * CS;
        for z in 0..CS {
            for x in 0..CS {
                let wx = ox + x;
                let wz = oz + z;
                let h = self.column_height(wx, wz);
                for y in 0..=h.max(SEA) {
                    let b = if y == 0 {
                        Block::Bedrock
                    } else if y > h {
                        Block::Water
                    } else if y == h {
                        if h <= SEA + 1 {
                            Block::Sand
                        } else if h >= 46 {
                            Block::Snow
                        } else {
                            Block::Grass
                        }
                    } else if y >= h - 3 {
                        if h <= SEA + 1 {
                            Block::Sand
                        } else {
                            Block::Dirt
                        }
                    } else {
                        Block::Stone
                    };
                    let mut b = b;
                    if y > 3 && y < h - 3 {
                        let cave = self
                            .noise
                            .get([wx as f64 * 0.05, y as f64 * 0.07, wz as f64 * 0.05]);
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
                let h = self.column_height(wx, wz);
                let Some(th) = self.tree_at(wx, wz, h) else { continue; };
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
        if let Some(edits) = self.edits.get(&c) {
            for (p, b) in edits {
                let lx = p.x.rem_euclid(CS);
                let lz = p.z.rem_euclid(CS);
                if p.y >= 0 && p.y < HEIGHT {
                    blocks[idx(lx, p.y, lz)] = *b;
                }
            }
        }
        blocks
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
        if lx == 0 {
            dirty.push(c + IVec2::new(-1, 0));
        }
        if lx == CS - 1 {
            dirty.push(c + IVec2::new(1, 0));
        }
        if lz == 0 {
            dirty.push(c + IVec2::new(0, -1));
        }
        if lz == CS - 1 {
            dirty.push(c + IVec2::new(0, 1));
        }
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

// ---------------------------------------------------------------- meshing

const PAD: i32 = 2;
const PX: usize = (CS + PAD * 2) as usize;
const PY: usize = (HEIGHT + PAD * 2) as usize;

struct Padded {
    d: Vec<Block>,
}

impl Padded {
    fn build(world: &VoxelWorld, c: IVec2) -> Self {
        let mut d = vec![Block::Air; PX * PY * PX];
        for pz in 0..PX {
            for px in 0..PX {
                let wx = c.x * CS + px as i32 - PAD;
                let wz = c.y * CS + pz as i32 - PAD;
                let cc = IVec2::new(wx.div_euclid(CS), wz.div_euclid(CS));
                let lx = wx.rem_euclid(CS);
                let lz = wz.rem_euclid(CS);
                if let Some(chunk) = world.chunks.get(&cc) {
                    for y in 0..HEIGHT {
                        d[Self::i(px, (y + PAD) as usize, pz)] = chunk[idx(lx, y, lz)];
                    }
                }
                for y in 0..PAD as usize {
                    d[Self::i(px, y, pz)] = Block::Stone;
                }
            }
        }
        Self { d }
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
const AO_LEVELS: [f32; 4] = [0.45, 0.65, 0.82, 1.0];

pub fn mesh_chunk(world: &VoxelWorld, c: IVec2) -> (Option<Mesh>, Option<Mesh>) {
    let pad = Padded::build(world, c);
    let mut solid = Buf::new();
    let mut water = Buf::new();
    let n_tiles = TILE_COUNT as f32;
    let eps = 0.02;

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
                    let tile = b.tile(*face) as f32;
                    let base = buf.pos.len() as u32;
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
                        if is_water && p[1] > y as f32 + 0.5 {
                            p[1] -= 0.125;
                        }
                        if !is_water {
                            let (ax, ay, az) = (x + n[0], y + n[1], z + n[2]);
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
                        let (tx, ty) = if *face == Face::Side {
                            if u[1] == 1 {
                                (*cv as f32, 1.0 - *cu as f32)
                            } else {
                                (*cu as f32, 1.0 - *cv as f32)
                            }
                        } else {
                            (*cu as f32, *cv as f32)
                        };
                        let fu = eps + tx * (1.0 - 2.0 * eps);
                        let fv = eps + ty * (1.0 - 2.0 * eps);
                        buf.pos.push(p);
                        buf.nor.push([n[0] as f32, n[1] as f32, n[2] as f32]);
                        buf.uv.push([(tile + fu) / n_tiles, fv]);
                        let l = shade * aos[k];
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

fn spawn_chunk(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    atlas: &Atlas,
    world: &VoxelWorld,
    c: IVec2,
) -> Vec<Entity> {
    let (solid, water) = mesh_chunk(world, c);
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

pub fn stream_chunks(
    mut commands: Commands,
    mut world: ResMut<VoxelWorld>,
    mut meshes: ResMut<Assets<Mesh>>,
    atlas: Res<Atlas>,
    mut loaded: ResMut<LoadedChunks>,
    mut dirty: ResMut<DirtyChunks>,
    player: Query<&Transform, With<Player>>,
) {
    let Ok(pt) = player.get_single() else { return; };
    let pc = IVec2::new(
        (pt.translation.x.floor() as i32).div_euclid(CS),
        (pt.translation.z.floor() as i32).div_euclid(CS),
    );
    let r = RENDER_DIST;

    // 1. Generate terrain data one ring beyond what we draw.
    let mut want = Vec::new();
    for dx in -(r + 1)..=(r + 1) {
        for dz in -(r + 1)..=(r + 1) {
            let c = pc + IVec2::new(dx, dz);
            if !world.chunks.contains_key(&c) {
                want.push(c);
            }
        }
    }
    want.sort_by_key(|c| (*c - pc).length_squared());
    for c in want.into_iter().take(GEN_BUDGET) {
        world.ensure_chunk(c);
    }

    // 2. Remesh chunks touched by edits.
    let dirty_list: Vec<IVec2> = dirty.0.drain().collect();
    for c in dirty_list {
        if let Some(old) = loaded.0.remove(&c) {
            for e in old {
                commands.entity(e).despawn();
            }
            let ents = spawn_chunk(&mut commands, &mut meshes, &atlas, &world, c);
            loaded.0.insert(c, ents);
        }
    }

    // 3. Mesh newly available chunks, nearest first.
    let mut todo = Vec::new();
    for dx in -r..=r {
        for dz in -r..=r {
            if dx * dx + dz * dz > r * r + r {
                continue;
            }
            let c = pc + IVec2::new(dx, dz);
            if !loaded.0.contains_key(&c) && neighbours_ready(&world, c) {
                todo.push(c);
            }
        }
    }
    todo.sort_by_key(|c| (*c - pc).length_squared());
    for c in todo.into_iter().take(MESH_BUDGET) {
        let ents = spawn_chunk(&mut commands, &mut meshes, &atlas, &world, c);
        loaded.0.insert(c, ents);
    }

    // 4. Unload far chunks.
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
    }
}
