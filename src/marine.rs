//! Tides wildlife, fishing and watercraft. All simulation and rendering budgets are bounded.
use bevy::prelude::*;
use crate::{
    blocks::{hash2, Block},
    player::{Hotbar, Player, PlayerInput, Selection},
    survival::Vitals,
    world::{chunk_of, VoxelWorld, SEA},
};
use std::f32::consts::TAU;

const MAX_MARINE:usize=24;
const MAX_PREDATORS:usize=2;
const MAX_SPAWN_GROUP:usize=3;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Species { Silverfin, Sunscale, RibbonRay, ReefStalker }
impl Species {
    fn index(self)->usize {match self {Self::Silverfin=>0,Self::Sunscale=>1,Self::RibbonRay=>2,Self::ReefStalker=>3}}
    fn speed(self)->f32 {match self {Self::Silverfin=>1.7,Self::Sunscale=>1.25,Self::RibbonRay=>0.85,Self::ReefStalker=>2.1}}
    fn health(self)->f32 {match self {Self::RibbonRay=>10.0,Self::ReefStalker=>14.0,_=>4.0}}
    fn name(self)->&'static str {match self {Self::Silverfin=>"Silverfin",Self::Sunscale=>"Sunscale",Self::RibbonRay=>"Ribbon ray",Self::ReefStalker=>"Reef stalker"}}
}
#[derive(Component)]
pub struct MarineCreature {
    species:Species, phase:f32, heading:Vec3, health:f32, attack_delay:f32,
}
#[derive(Resource, Default)]
pub struct MarineClock { elapsed:f32, serial:u32 }
#[derive(Resource)]
pub struct MarineArt {
    cube:Handle<Mesh>, bodies:[Handle<StandardMaterial>;4], fin:Handle<StandardMaterial>,
    raft:Handle<StandardMaterial>, float:Handle<StandardMaterial>,
}
#[derive(Component)]
pub struct RaftModel;
#[derive(Component)]
pub struct FishingFloat;
#[derive(Resource, Default)]
pub struct Fishing {
    pub cast:Option<Vec3>, pub remaining:f32, serial:u32,
}
pub fn setup(mut commands:Commands,mut meshes:ResMut<Assets<Mesh>>,mut materials:ResMut<Assets<StandardMaterial>>){
    let mut material=|rgb:[f32;3]| materials.add(StandardMaterial{base_color:Color::srgb(rgb[0],rgb[1],rgb[2]),unlit:true,..default()});
    let art=MarineArt {cube:meshes.add(Cuboid::new(1.0,1.0,1.0)),
        bodies:[material([0.48,0.72,0.76]),material([0.90,0.65,0.26]),material([0.36,0.47,0.65]),material([0.34,0.16,0.31])],
        fin:material([0.12,0.23,0.28]),raft:material([0.59,0.43,0.22]),float:material([0.90,0.50,0.25])};
    // The separate opaque visual models never sit on the same plane as liquid or UI.
    commands.spawn((Mesh3d(art.cube.clone()),MeshMaterial3d(art.raft.clone()),
        Transform::from_scale(Vec3::new(1.45,0.15,2.15)),Visibility::Hidden,RaftModel));
    commands.spawn((Mesh3d(art.cube.clone()),MeshMaterial3d(art.float.clone()),
        Transform::from_scale(Vec3::splat(0.22)),Visibility::Hidden,FishingFloat));
    commands.insert_resource(art);
}
fn water_at(world:&VoxelWorld,pos:Vec3)->bool{
    let p=pos.floor().as_ivec3();
    world.chunks.contains_key(&chunk_of(p)) && world.submerged(pos)
}
fn swim_clear(world:&VoxelWorld,pos:Vec3)->bool{
    // Sample actual volume around the body; unloaded cells and solid reef cannot be traversed.
    [Vec3::ZERO,Vec3::X*0.24,-Vec3::X*0.24,Vec3::Z*0.24,-Vec3::Z*0.24,Vec3::Y*0.18,-Vec3::Y*0.18]
        .iter().all(|v|water_at(world,pos+*v))
}
fn spawn_creature(commands:&mut Commands,art:&MarineArt,species:Species,pos:Vec3,phase:f32){
    let body=match species{Species::Silverfin=>Vec3::new(0.25,0.24,0.68),Species::Sunscale=>Vec3::new(0.22,0.38,0.51),Species::RibbonRay=>Vec3::new(1.08,0.13,0.64),Species::ReefStalker=>Vec3::new(0.59,0.48,1.03)};
    let tail=match species{Species::RibbonRay=>Vec3::new(0.10,0.08,0.52),_=>Vec3::new(0.12,0.39,0.23)};
    commands.spawn((Transform::from_translation(pos),Visibility::Inherited,
        MarineCreature{species,phase,heading:Vec3::new(phase.cos(),0.0,phase.sin()),health:species.health(),attack_delay:0.0}))
        .with_children(|p|{
            p.spawn((Mesh3d(art.cube.clone()),MeshMaterial3d(art.bodies[species.index()].clone()),Transform::from_scale(body)));
            p.spawn((Mesh3d(art.cube.clone()),MeshMaterial3d(art.fin.clone()),Transform::from_xyz(0.0,0.0,body.z*0.5+tail.z*0.5+0.025).with_scale(tail)));
            if species!=Species::RibbonRay {
                p.spawn((Mesh3d(art.cube.clone()),MeshMaterial3d(art.fin.clone()),Transform::from_xyz(0.0,body.y*0.5+0.08,0.025).with_scale(Vec3::new(0.08,0.16,0.23))));
            }
        });
}

fn fish_target(world:&VoxelWorld,origin:Vec3,dir:Vec3)->Option<Vec3>{
    // A cast stops at rock, plants, or the first exposed water cell; it cannot pass through walls.
    for i in 1..=48 {
        let pos=origin+dir*(i as f32*0.25);
        let p=pos.floor().as_ivec3();
        if !world.chunks.contains_key(&chunk_of(p)){return None;}
        let b=world.get(p);
        if b.is_solid(){return None;}
        if b.is_water() && !world.get(p+IVec3::Y).is_water() {
            return Some(Vec3::new(pos.x,world.liquid_surface(p)+0.10,pos.z));
        }
    }
    None
}

pub fn tick(
    mut commands:Commands,time:Res<Time>,world:Res<VoxelWorld>,art:Res<MarineArt>,
    mut clock:ResMut<MarineClock>,mut fishing:ResMut<Fishing>,mut vitals:ResMut<Vitals>,
    mut hotbar:ResMut<Hotbar>,mut input:ResMut<PlayerInput>,selection:Res<Selection>,
    mut player:Query<(&Transform,&mut Player)>,
    mut mobs:Query<(Entity,&mut Transform,&mut MarineCreature),Without<Player>>,
){
    let Ok((camera,mut player))=player.get_single_mut() else{return;};
    let dt=time.delta_secs().min(0.05);
    let pos=camera.translation;
    // The selected item determines the contextual action. The raft stays owned when deployed.
    if input.action {
        match hotbar.block() {
            Block::Raft if !hotbar.survival || hotbar.count(Block::Raft)>0 => {
                if player.rafting {player.rafting=false;hotbar.notice="Raft packed".into();}
                else if crate::player::raft_waterline(&world,pos-Vec3::Y*1.62).is_some() {
                    player.rafting=true;player.flying=false;player.vel=Vec3::ZERO;hotbar.notice="Raft deployed. Jump to dismount.".into();
                } else {hotbar.notice="Deploy the raft beside open water".into();}
                hotbar.label_timer=4.0;
            }
            Block::FishingRod if !hotbar.survival || hotbar.count(Block::FishingRod)>0=>{
                if fishing.cast.is_some(){fishing.cast=None;hotbar.notice="Cast canceled".into();}
                else if world.submerged(pos){hotbar.notice="Cast from the surface".into();}
                else if let Some(target)=fish_target(&world,pos,*camera.forward()){
                    fishing.serial=fishing.serial.wrapping_add(1);
                    fishing.cast=Some(target);fishing.remaining=2.0+hash2(fishing.serial as i32,world.seed as i32,133)*2.5;
                    hotbar.notice="Line cast - wait for your catch".into();
                }else{hotbar.notice="Aim at nearby open water".into();}
                hotbar.label_timer=5.0;
            }
            _=>{if player.rafting{player.rafting=false;}else{hotbar.notice="Select a raft or fishing rod".into();hotbar.label_timer=2.0;}}
        }
    }
    if let Some(target)=fishing.cast {
        let cell=(target-Vec3::Y*0.20).floor().as_ivec3();
        if pos.distance(target)>15.0 || world.submerged(pos)||!world.get(cell).is_water(){
            fishing.cast=None;
            hotbar.notice="Line reeled in".into();hotbar.label_timer=2.0;
        } else {
            fishing.remaining-=dt;
            if fishing.remaining<=0.0{
                fishing.cast=None;
                if hotbar.count(Block::Fish)<999{hotbar.add(Block::Fish,1);hotbar.notice="Caught a Silverfin".into();}
                else{hotbar.notice="Fish stack full".into();}
                hotbar.label_timer=4.0;
            }
        }
    }
    if world.generator!=2 {return;}
    let submerged=world.submerged(pos);
    let mut attack=None;
    if input.break_ {
        let block_distance=selection.hit.map(|(hit,_)|pos.distance(hit.as_vec3()+Vec3::splat(0.5))).unwrap_or(6.0);
        let mut best=3.8f32;
        for (e,tf,_) in mobs.iter(){
            let off=tf.translation-pos;let d=off.length();
            if d>0.05&&d<best&&d<block_distance+0.2&&camera.forward().dot(off/d)>0.93 {
                best=d;attack=Some(e);
            }
        }
    }
    let mut count=0usize;let mut predators=0usize;
    for (entity,mut tf,mut mob) in &mut mobs {
        let to_player=pos-tf.translation;let distance=to_player.length();
        if distance>35.0 || !water_at(&world,tf.translation) {commands.entity(entity).despawn_recursive();continue;}
        if attack==Some(entity){
            input.break_=false;mob.health-=4.0;
            if mob.health<=0.0{
                if hotbar.survival {hotbar.add(Block::Fish,if mob.species==Species::RibbonRay{2}else{1});}
                hotbar.notice=format!("Caught {}",mob.species.name());hotbar.label_timer=3.0;
                commands.entity(entity).despawn_recursive();continue;
            }
        }
        count+=1;if mob.species==Species::ReefStalker{predators+=1;}
        mob.attack_delay=(mob.attack_delay-dt).max(0.0);
        mob.phase=(mob.phase+dt*0.35).rem_euclid(TAU);
        let aggressive=mob.species==Species::ReefStalker && hotbar.survival && submerged && distance<9.0;
        let evade=mob.species!=Species::ReefStalker && submerged && distance<2.8;
        let idle=Vec3::new(mob.phase.cos(),(mob.phase*2.0).sin()*0.22,mob.phase.sin());
        let target=if aggressive {to_player.normalize_or_zero()}else if evade {-to_player.normalize_or_zero()}else{idle.normalize_or_zero()};
        let heading=mob.heading.lerp(target,(dt*1.6).min(1.0)).normalize_or_zero();
        let step=heading*mob.species.speed()*dt*(if evade{1.6}else{1.0});
        if swim_clear(&world,tf.translation+step) {
            tf.translation+=step;mob.heading=heading;
        }else{
            mob.phase=(mob.phase+0.65).rem_euclid(TAU);mob.heading=Vec3::new(-heading.z,0.18,heading.x).normalize_or_zero();
        }
        if mob.heading.length_squared()>0.1 {
            tf.rotation=Quat::from_rotation_y((-mob.heading.x).atan2(-mob.heading.z));
        }
        if aggressive&&distance<1.3&&mob.attack_delay<=0.0 {
            vitals.health=(vitals.health-2.0).max(0.0);mob.attack_delay=1.8;
        }
    }
    clock.elapsed+=dt;
    if count>=MAX_MARINE || clock.elapsed<1.2{return;}
    clock.elapsed=0.0;clock.serial=clock.serial.wrapping_add(1);
    // Spawn just outside the player's immediate view, but only inside loaded, navigable water.
    let a=hash2(clock.serial as i32,world.seed as i32,132)*TAU;
    let radius=5.0+hash2(clock.serial as i32,world.seed as i32,142)*9.0;
    let x=(pos.x+a.cos()*radius).floor() as i32;let z=(pos.z+a.sin()*radius).floor() as i32;
    let h=world.column_height(x,z);
    if h>SEA-4{return;}
    let y=(pos.y-1.0).clamp(h as f32+1.8,SEA as f32-1.2);
    let center=Vec3::new(x as f32+0.5,y,z as f32+0.5);
    if !swim_clear(&world,center){return;}
    let roll=hash2(clock.serial as i32,world.seed as i32,143);
    let species=if h<11&&roll<0.16&&predators<MAX_PREDATORS{Species::ReefStalker}
        else if roll<0.22{Species::RibbonRay}else if roll<0.55{Species::Sunscale}else{Species::Silverfin};
    let group=if matches!(species,Species::Silverfin|Species::Sunscale){MAX_SPAWN_GROUP}else{1};
    for i in 0..group.min(MAX_MARINE-count){
        let p=center+Vec3::new(i as f32*0.75,0.0,i as f32*0.38);
        if swim_clear(&world,p){spawn_creature(&mut commands,&art,species,p,a+i as f32*0.21);}
    }
}

pub fn update_models(player:Query<(&Transform,&Player)>,fishing:Res<Fishing>,
    mut rafts:Query<(&mut Transform,&mut Visibility),(With<RaftModel>,Without<Player>,Without<FishingFloat>)>,
    mut floats:Query<(&mut Transform,&mut Visibility),(With<FishingFloat>,Without<Player>,Without<RaftModel>)>){
    if let Ok((t,p))=player.get_single(){
        for (mut tf,mut v) in &mut rafts {
            *v=if p.rafting {Visibility::Inherited}else{Visibility::Hidden};
            if p.rafting {tf.translation=t.translation-Vec3::Y*1.69;tf.rotation=Quat::from_rotation_y(p.yaw);}
        }
    }
    for (mut tf,mut v) in &mut floats {
        *v=if fishing.cast.is_some(){Visibility::Inherited}else{Visibility::Hidden};
        if let Some(p)=fishing.cast{tf.translation=p;}
    }
}

#[cfg(test)]
mod tests{
    use super::*;
    use crate::world::{CS,HEIGHT};
    fn fixture()->VoxelWorld{
        let mut w=VoxelWorld::new(1,2);
        let mut blocks=vec![Block::Air;(CS*CS*HEIGHT) as usize];
        for y in 7..=SEA {for z in 0..CS{for x in 0..CS{
            blocks[((y*CS+z)*CS+x) as usize]=Block::Water;
        }}}
        w.chunks.insert(IVec2::ZERO,blocks);w
    }
    #[test]
    fn marine_collision_and_fishing_cast(){
        let mut w=fixture();
        assert!(swim_clear(&w,Vec3::new(8.5,18.5,8.5)));
        assert!(!swim_clear(&w,Vec3::new(16.1,18.5,8.5)));
        assert!(!swim_clear(&w,Vec3::new(8.5,24.5,8.5)));
        let surface=fish_target(&w,Vec3::new(8.5,24.0,8.5),Vec3::NEG_Y).unwrap();
        assert!((surface.y-(SEA as f32+0.975)).abs()<0.01);
        w.set_block(IVec3::new(8,23,8),Block::Stone);
        assert!(fish_target(&w,Vec3::new(8.5,24.0,8.5),Vec3::NEG_Y).is_none());
    }
    #[test]
    fn raft_requires_a_real_liquid_surface_and_clear_headroom(){
        let mut w=fixture();
        assert!(crate::player::raft_waterline(&w,Vec3::new(8.5,22.0,8.5)).is_some());
        assert!(crate::player::raft_waterline(&w,Vec3::new(8.5,8.0,8.5)).is_none());
        w.set_block(IVec3::new(8,23,8),Block::Stone);
        assert!(crate::player::raft_waterline(&w,Vec3::new(8.5,22.0,8.5)).is_none());
    }
}
