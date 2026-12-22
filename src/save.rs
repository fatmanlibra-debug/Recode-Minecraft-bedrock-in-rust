//! Saving and loading the world (player edits, position, time of day).

use std::fs;
use crate::launch::LaunchConfig;
use crate::survival::Vitals;

use bevy::prelude::*;
use bevy::window::AppLifecycle;
use serde::{Deserialize, Serialize};

use crate::blocks::{Block,BLOCK_COUNT,PAGE_COUNT};
use crate::player::{Hotbar, InitialState, Player, SpawnPoint};
use crate::sky::TimeOfDay;
use crate::world::VoxelWorld;


#[derive(Serialize, Deserialize)]
struct SaveData {
    seed: u32,
    pos: [f32; 3],
    yaw: f32,
    pitch: f32,
    slot: usize,
    time: f32,
    flying: bool,
    edits: Vec<([i32; 3], u8)>,
    #[serde(default)] page: usize,
    #[serde(default)] hotbar_slots:Option<[u8;9]>,
    #[serde(default)] inventory: [u16; 21],
    #[serde(default = "full_health")] health: f32,
    #[serde(default = "full_health")] hunger: f32,
    #[serde(default)] generator: u8,
    #[serde(default)] inventory_extra: [u16;18],
    #[serde(default)] inventory_aquatic: [u16;27],
    #[serde(default)] inventory_depths: [u16;10],
    #[serde(default)] inventory_islands: [u16;18],
    #[serde(default)] inventory_homestead: [u16;13],
    #[serde(default)] inventory_expanse:[u16;9],
    #[serde(default)] inventory_trailcraft:[u16;9],
    #[serde(default)] tool_wear:[u16;6],
    #[serde(default)] storage: Vec<([i32;3],Vec<(u8,u16)>)>,
    #[serde(default)] camp: Option<[i32;3]>,
    #[serde(default)] equipped: Option<u8>,

}

fn full_health() -> f32 { 20.0 }

#[derive(Resource)]
pub struct SaveProtection(pub bool);

fn parse_world(text:&str)->Result<SaveData,String>{
    let d=ron::from_str::<SaveData>(text).map_err(|e|e.to_string())?;
    if d.generator>7 {return Err("World requires a newer terrain generator".into());}
    if d.edits.iter().any(|(p,id)|*id as usize>=crate::blocks::WORLD_BLOCK_COUNT||p[1]<0||p[1]>=crate::world::height_limit(d.generator)){return Err("World contains blocks from a newer engine".into());}
    if d.hotbar_slots.is_some_and(|ids|ids.iter().any(|&id|id as usize>=BLOCK_COUNT||(116..=123).contains(&id))){return Err("Unsupported hotbar item".into());}
    let edits:std::collections::HashMap<_,_>=d.edits.iter().map(|&(pos,id)|(pos,id)).collect();
    let mut seen=std::collections::HashSet::new();
    for (pos,slots) in &d.storage {
        if !seen.insert(*pos)||edits.get(pos)!=Some(&(Block::SupplyCrate as u8))||slots.len()>9
            ||pos[1]<0||pos[1]>=crate::world::height_limit(d.generator)||pos[0].unsigned_abs()>=1_000_000||pos[2].unsigned_abs()>=1_000_000{
            return Err("Invalid supply crate location or capacity".into())
        }
        let mut ids=std::collections::HashSet::new();
        if slots.iter().any(|&(id,n)|!crate::homestead::storable(id)||n==0||n>99||!ids.insert(id)){
            return Err("Invalid supply crate contents".into())
        }
    }
    if let Some(pos)=d.camp {
        if edits.get(&pos)!=Some(&(Block::CampMat as u8))||pos[1]<0||pos[1]>=crate::world::height_limit(d.generator)-2
            ||pos[0].unsigned_abs()>=1_000_000||pos[2].unsigned_abs()>=1_000_000{
            return Err("Invalid camp marker".into())
        }
    }
    if d.equipped.is_some_and(|id|!matches!(Block::from_u8(id),Block::ReedVest|Block::IronVest)){
        return Err("Invalid equipped vest".into());
    }
    Ok(d)
}

fn load(config: &LaunchConfig) -> Result<Option<SaveData>,String> {
    let path=config.world_path();
    match fs::read_to_string(&path){
        Ok(text)=>parse_world(&text).map(Some),
        Err(e) if e.kind()==std::io::ErrorKind::NotFound=>Ok(None),
        Err(e)=>Err(e.to_string()),
    }
}

/// Runs before everything else: builds the world resource and the initial player state.
pub fn init_world(mut commands: Commands, config: Res<LaunchConfig>) {
    let path=config.world_path();
    let recovery=path.with_extension("recovery");
    let (save,protected)=match load(&config){
        Ok(save)=>{let _=fs::remove_file(&recovery);(save,false)},
        Err(e)=>{
            error!("World save protected: {e}. Temporary session will not write to original.");
            if let Err(err)=fs::write(&recovery,e.as_bytes()){error!("Could not write recovery marker: {err}");}
            let copy=path.with_extension("unreadable.ron");
            if !copy.exists(){let _=fs::copy(&path,&copy);}
            (None,true)
        }
    };
    commands.insert_resource(SaveProtection(protected));
    let seed = save.as_ref().map(|s| s.seed).unwrap_or(config.seed);
    // Old RON saves omit generator and therefore always regenerate legacy terrain.
    let generator=save.as_ref().map(|s|s.generator.min(7)).unwrap_or(config.generator);
    info!("EXPANSE_WORLD generator={} height={} sea={}",generator,crate::world::height_limit(generator),crate::world::sea_level(generator));
    let mut world = VoxelWorld::new(seed,generator);
    if let Some(ref s)=save {
        let architectural=s.edits.iter().filter(|(_,id)|(124..=132).contains(id)).count();
        if architectural>0{info!("TRAILCRAFT_ARCHITECTURE_LOADED blocks={architectural}");}
        for (p,b) in &s.edits {world.add_edit(IVec3::new(p[0],p[1],p[2]),Block::from_u8(*b));}
        for (p,slots) in &s.storage {world.storage.insert(IVec3::from_array(*p),slots.clone());}
        world.camp=s.camp.map(IVec3::from_array);

    }
    let mut spawn = world.find_spawn();
    world.ensure_chunk(crate::world::chunk_of(spawn.floor().as_ivec3()));
    // Move the respawn above any tree/structure at the chosen dry column.
    let cell=spawn.floor().as_ivec3();
    for y in cell.y..world.height_limit() {
        let p=IVec3::new(cell.x,y,cell.z);
        if !world.get(p).is_solid() && !world.get(p+IVec3::Y).is_solid() && world.get(p-IVec3::Y).is_solid() {
            spawn.y=y as f32;break;
        }
    }
    if let Some(camp)=world.camp {
        world.ensure_chunk(crate::world::chunk_of(camp));
        if world.get(camp)==Block::CampMat&&world.get(camp+IVec3::Y)==Block::Air&&world.get(camp+IVec3::Y*2)==Block::Air {
            spawn=camp.as_vec3()+Vec3::new(0.5,1.0,0.5);
        }
    }
    let init = if let Some(s) = save {
        let mut inventory=[0;BLOCK_COUNT];
        inventory[..21].copy_from_slice(&s.inventory.map(|n|n.min(999)));
        inventory[21..39].copy_from_slice(&s.inventory_extra.map(|n|n.min(999)));
        inventory[39..66].copy_from_slice(&s.inventory_aquatic.map(|n|n.min(999)));
        inventory[66..76].copy_from_slice(&s.inventory_depths.map(|n|n.min(999)));
        inventory[76..94].copy_from_slice(&s.inventory_islands.map(|n|n.min(999)));
        inventory[94..107].copy_from_slice(&s.inventory_homestead.map(|n|n.min(999)));
        inventory[107..116].copy_from_slice(&s.inventory_expanse.map(|n|n.min(999)));
        inventory[124..133].copy_from_slice(&s.inventory_trailcraft.map(|n|n.min(999)));
        InitialState {
            pos: if s.pos.iter().all(|v| v.is_finite() && v.abs() < 1_000_000.0) { Vec3::from(s.pos) } else { spawn },
            yaw: if s.yaw.is_finite() { s.yaw } else { 0.0 },
            pitch: if s.pitch.is_finite() { s.pitch.clamp(-1.54,1.54) } else { 0.0 },
            slot: s.slot,
            time: if s.time.is_finite() { s.time.rem_euclid(1.0) } else {0.2},
            flying: s.flying && !config.survival,
            page: s.page.min(PAGE_COUNT-1), hotbar_slots:s.hotbar_slots, inventory, health: if s.health.is_finite() { s.health.clamp(1.0,20.0) } else { 20.0 },
            hunger:if s.hunger.is_finite(){s.hunger.clamp(0.0,20.0)}else{20.0},
            equipped:s.equipped.map(Block::from_u8).filter(|&b|inventory[b as usize]>0),
            tool_wear:s.tool_wear,
        }
    } else {
        let mut inventory=[0;BLOCK_COUNT];
        let mut start=spawn;
        if config.deep_dive && generator>=7{
            if let Some(dive)=world.find_deep_start(){
                let cell=dive.floor().as_ivec3();
                world.ensure_chunk(crate::world::chunk_of(cell));
                if world.get(cell).is_water()&&world.get(cell+IVec3::Y).is_water()&&world.get(cell+IVec3::Y*2).is_water(){
                    start=dive;inventory[Block::DiveMask as usize]=1;inventory[Block::DiveFins as usize]=1;
                    inventory[Block::DriedFish as usize]=4;inventory[Block::SoundingCompass as usize]=1;
                    info!("DEEPWATER_EXPEDITION depth={}",world.sea_level() as f32-dive.y);
                }
            }
        }else if config.expedition && generator>=2 {
            if let Some(reef)=world.find_reef_start(){
                'search: for dz in -3i32..=3 {for dx in -3i32..=3 {
                    let candidate=reef+Vec3::new(dx as f32,0.0,dz as f32);
                    let p=candidate.floor().as_ivec3();
                    world.ensure_chunk(crate::world::chunk_of(p));
                    if world.get(p).is_water() && world.get(p+IVec3::Y).is_water() && world.get(p+IVec3::Y*2).is_water() {
                        start=candidate;inventory[Block::DiveMask as usize]=1;inventory[Block::DriedFish as usize]=3;
                        break 'search;
                    }
                }}
            }
        }
        info!("New world generator={} expedition={} feet={:?}",generator,config.expedition,start);
        InitialState {
            pos: start,
            yaw: 0.0,
            pitch: -0.1,
            slot: 0,
            time: 0.2,
            flying: false,
            page: 0, hotbar_slots:None, inventory, health: 20.0,hunger:20.0,equipped:None,tool_wear:[0;6],
        }
    };
    // Make sure the ground under the player exists before the first physics step.
    let pc = IVec2::new((init.pos.x.floor() as i32).div_euclid(16), (init.pos.z.floor() as i32).div_euclid(16));
    for dx in -1..=1 {
        for dz in -1..=1 {
            world.ensure_chunk(pc + IVec2::new(dx, dz));
        }
    }
    commands.insert_resource(TimeOfDay(init.time));
    commands.insert_resource(SpawnPoint(spawn));
    commands.insert_resource(init);
    commands.insert_resource(world);
}

fn write_save(
    world: &VoxelWorld,
    player: &Query<(&Transform, &Player)>,
    hotbar: &Hotbar,
    tod: &TimeOfDay,
    config: &LaunchConfig,
    vitals: &Vitals,
) {
    let Ok((tf, p)) = player.get_single() else { return; };
    let feet = tf.translation - Vec3::Y * 1.62;
    let data = SaveData {
        seed: world.seed,
        pos: feet.to_array(),
        yaw: p.yaw,
        pitch: p.pitch,
        slot: hotbar.selected,
        time: tod.0,
        flying: p.flying,
        edits: world.all_edits(),
        page: hotbar.page,
        hotbar_slots:hotbar.slots.map(|s|s.map(|b|b as u8)),
        inventory: hotbar.inventory[..21].try_into().expect("legacy inventory length"),
        inventory_extra: hotbar.inventory[21..39].try_into().expect("Frontier inventory length"),
        inventory_aquatic: hotbar.inventory[39..66].try_into().expect("Tides inventory length"),
        inventory_depths: hotbar.inventory[66..76].try_into().expect("Depths inventory length"),
        inventory_islands: hotbar.inventory[76..94].try_into().expect("Islands inventory length"),
        inventory_homestead:hotbar.inventory[94..107].try_into().expect("Homestead inventory length"),
        inventory_expanse:hotbar.inventory[107..116].try_into().expect("Expanse inventory length"),
        inventory_trailcraft:hotbar.inventory[124..133].try_into().expect("Trailcraft inventory length"),
        tool_wear:hotbar.tool_wear,
        storage:world.storage.iter().filter(|(_,slots)|!slots.is_empty()).map(|(p,slots)|(p.to_array(),slots.clone())).collect(),
        camp:world.camp.map(|p|p.to_array()),
        equipped:hotbar.equipped.filter(|&b|hotbar.count(b)>0).map(|b|b as u8),
        health: vitals.health, hunger:vitals.hunger, generator:world.generator,
    };
    let path = config.world_path();
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    match ron::ser::to_string(&data) {
        Ok(text) => {
            let tmp = path.with_extension("tmp");
            if fs::write(&tmp, text).is_ok() {
                if let Err(e) = fs::rename(&tmp, &path) {
                    warn!("Could not finalize save: {e}");
                }
            }
        }
        Err(e) => warn!("Could not serialize save: {e}"),
    }
}

pub fn autosave(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    mut lifecycle: EventReader<AppLifecycle>,
    world: Res<VoxelWorld>,
    player: Query<(&Transform, &Player)>,
    hotbar: Res<Hotbar>,
    tod: Res<TimeOfDay>,
    config: Res<LaunchConfig>,
    vitals: Res<Vitals>,
    mut timer: Local<f32>,
    protection: Res<SaveProtection>,
) {
    if protection.0{return;}
    *timer += time.delta_secs();
    let mut now = keys.just_pressed(KeyCode::F5);
    for ev in lifecycle.read() {
        if matches!(ev, AppLifecycle::WillSuspend | AppLifecycle::Suspended) {
            now = true;
        }
    }
    if now || *timer > 10.0 {
        *timer = 0.0;
        write_save(&world, &player, &hotbar, &tod, &config, &vitals);
    }
}


#[cfg(test)]
mod migration_tests {
    use super::*;
    #[test]
    fn frontier_inventory_and_generator_roundtrip() {
        let old=r#"(seed:12,pos:(1.0,25.0,2.0),yaw:0.0,pitch:0.0,slot:0,time:0.2,flying:false,edits:[((2,20,-1),20)],page:3,inventory:(0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0),inventory_extra:(1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18),generator:1)"#;
        let mut d=parse_world(old).unwrap();
        assert!(parse_world(&old.replace("generator:1","generator:99")).is_err());
        assert!(parse_world(&old.replace("((2,20,-1),20)","((2,20,-1),255)")).is_err());
        assert!(parse_world("(broken)").is_err());
        assert_eq!(d.generator,1);assert_eq!(d.inventory_extra[17],18);assert_eq!(d.inventory_aquatic,[0;27]);assert_eq!(d.inventory_depths,[0;10]);
        d.generator=3;d.inventory_aquatic[17]=42;d.inventory_depths[9]=99;d.inventory_islands[17]=88;d.edits.push(([3,15,4],42));
        let d:SaveData=ron::from_str(&ron::to_string(&d).unwrap()).unwrap();
        assert_eq!(d.generator,3);assert_eq!(d.inventory_depths[9],99);assert_eq!(d.inventory_islands[17],88);assert_eq!(d.inventory_aquatic[17],42);assert_eq!(d.edits[1].1,42);
    }
}

#[cfg(test)]
mod estuary_save_tests{
    use super::*;
    #[test]fn persistent_flow_and_toolbar_upgrade(){
        let text="(seed:12,pos:(1.0,64.0,2.0),yaw:0.0,pitch:0.0,slot:3,time:0.2,flying:false,edits:[((1,65,2),116)],generator:5,hotbar_slots:Some((6,3,0,9,0,0,0,0,0)))";
        let d=parse_world(text).unwrap();assert_eq!(d.edits[0].1,116);assert_eq!(d.hotbar_slots.unwrap()[3],9);
        let r=ron::to_string(&d).unwrap();assert!(parse_world(&r).is_ok());
        assert!(parse_world(&text.replace("Some((6,3,0,9","Some((116,3,0,9")).is_err());
    }
}
