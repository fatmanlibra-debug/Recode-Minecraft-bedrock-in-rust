//! Tides wildlife, fishing and watercraft. All simulation and rendering budgets are bounded.
use bevy::prelude::*;
use crate::{
    blocks::{hash2, Block},
    player::{Hotbar, Player, PlayerInput, Selection},
    survival::Vitals,
    world::{chunk_of, VoxelWorld, SEA},
};
use std::f32::consts::TAU;

const MAX_MARINE:usize=32;
const MAX_PREDATORS:usize=2;
const MAX_SPAWN_GROUP:usize=3;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Species { Silverfin, Sunscale, RibbonRay, ReefStalker, Shellback, Needlefish, LanternEel, GlassRay, CrownJelly, ReefCrab, Emberfin, Sawbill }
impl Species {
    fn index(self)->usize {match self {Self::Silverfin=>0,Self::Sunscale=>1,Self::RibbonRay=>2,Self::ReefStalker=>3,Self::Shellback=>4,Self::Needlefish=>5,Self::LanternEel=>6,Self::GlassRay=>7,Self::CrownJelly=>8,Self::ReefCrab=>9,Self::Emberfin=>10,Self::Sawbill=>11}}
    fn speed(self)->f32 {match self {Self::Silverfin=>1.7,Self::Sunscale=>1.25,Self::RibbonRay=>0.85,Self::ReefStalker=>2.1,Self::Shellback=>0.65,Self::Needlefish=>2.3,Self::LanternEel=>1.35,Self::GlassRay=>0.9,Self::CrownJelly=>0.42,Self::ReefCrab=>0.72,Self::Emberfin=>1.85,Self::Sawbill=>2.45}}
    fn health(self)->f32 {match self {Self::RibbonRay=>10.0,Self::ReefStalker=>14.0,Self::Shellback=>14.0,Self::GlassRay=>8.0,Self::LanternEel=>6.0,_=>4.0}}
    fn name(self)->&'static str {match self {Self::Silverfin=>"Silverfin",Self::Sunscale=>"Sunscale",Self::RibbonRay=>"Ribbon ray",Self::ReefStalker=>"Reef stalker",Self::Shellback=>"Shellback",Self::Needlefish=>"Needlefish",Self::LanternEel=>"Lantern eel",Self::GlassRay=>"Glass ray",Self::CrownJelly=>"Crown jelly",Self::ReefCrab=>"Reef crab",Self::Emberfin=>"Emberfin",Self::Sawbill=>"Sawbill"}}
}
#[derive(Component)]
pub struct MarineCreature {
    species:Species, phase:f32, heading:Vec3, health:f32, attack_delay:f32,
}
#[derive(Resource, Default)]
pub struct MarineClock { elapsed:f32, serial:u32, tool_cooldown:f32 }
#[derive(Resource)]
pub struct MarineArt {
    cube:Handle<Mesh>, bodies:[Handle<StandardMaterial>;12], eye:Handle<StandardMaterial>, ivory:Handle<StandardMaterial>, fin:Handle<StandardMaterial>,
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
pub fn setup(mut commands:Commands,mut meshes:ResMut<Assets<Mesh>>,mut materials:ResMut<Assets<StandardMaterial>>, mut images:ResMut<Assets<Image>>){
    let scales=crate::pelt::coat(&mut images,0);
    let bars=crate::pelt::coat(&mut images,1);
    let mut material=|rgb:[f32;3]| materials.add(StandardMaterial{base_color:Color::srgb(rgb[0],rgb[1],rgb[2]),unlit:true,..default()});
    let mut art=MarineArt {cube:meshes.add(Cuboid::new(1.0,1.0,1.0)),
        bodies:[material([0.48,0.72,0.76]),material([0.90,0.65,0.26]),material([0.36,0.47,0.65]),material([0.34,0.16,0.31]),material([0.38,0.53,0.28]),material([0.38,0.65,0.62]),material([0.11,0.48,0.62]),material([0.62,0.81,0.86]),material([0.91,0.49,0.94]),material([0.98,0.36,0.19]),material([1.,0.48,0.08]),material([0.24,0.73,0.83])],
        eye:material([0.04,0.06,0.10]),ivory:material([1.,0.92,0.70]),
        fin:material([0.12,0.23,0.28]),raft:material([0.59,0.43,0.22]),float:material([0.90,0.50,0.25])};
    for (i,m) in art.bodies.iter_mut().enumerate(){
        materials.get_mut(&*m).unwrap().base_color_texture=Some(if i%2==0{scales.clone()}else{bars.clone()});
    }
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
    let body=match species{Species::Silverfin=>Vec3::new(0.25,0.24,0.68),Species::Sunscale=>Vec3::new(0.22,0.38,0.51),Species::RibbonRay=>Vec3::new(1.08,0.13,0.64),Species::ReefStalker=>Vec3::new(0.59,0.48,1.03),Species::Shellback=>Vec3::new(0.75,0.35,0.95),Species::Needlefish=>Vec3::new(0.15,0.14,1.15),Species::LanternEel=>Vec3::new(0.24,0.24,1.32),Species::GlassRay=>Vec3::new(1.35,0.12,0.77),Species::CrownJelly=>Vec3::new(0.68,0.35,0.68),Species::ReefCrab=>Vec3::new(0.52,0.24,0.40),Species::Emberfin=>Vec3::new(0.26,0.33,0.63),Species::Sawbill=>Vec3::new(0.32,0.32,1.16)};
    let tail=match species{Species::RibbonRay|Species::GlassRay=>Vec3::new(0.10,0.08,0.52),Species::LanternEel=>Vec3::new(0.14,0.17,0.6),_=>Vec3::new(0.12,0.39,0.23)};
    commands.spawn((Transform::from_translation(pos),Visibility::Inherited,
        MarineCreature{species,phase,heading:Vec3::new(phase.cos(),0.0,phase.sin()),health:species.health(),attack_delay:0.0}))
        .with_children(|p|{
            p.spawn((Mesh3d(art.cube.clone()),MeshMaterial3d(art.bodies[species.index()].clone()),Transform::from_scale(body)));
            {
                let mut piece=|at:Vec3,size:Vec3,m:&Handle<StandardMaterial>|{
                    p.spawn((Mesh3d(art.cube.clone()),MeshMaterial3d(m.clone()),Transform::from_translation(at).with_scale(size)));
                };
                let skin=&art.bodies[species.index()];
                if species==Species::CrownJelly {
                    piece(Vec3::Y*0.21,Vec3::new(0.43,0.15,0.43),&art.bodies[7]);
                    for i in 0..6{
                        let a=i as f32*TAU/6.;let len=0.44+0.12*(i%3) as f32;
                        piece(Vec3::new(a.cos()*0.22,-0.16-len*0.5,a.sin()*0.22),Vec3::new(0.075,len,0.075),if i%2==0{skin}else{&art.bodies[7]});
                    }
                    return;
                }
                for sign in [-1.,1.]{
                    let eye=Vec3::new(sign*body.x*0.49,body.y*0.14,-body.z*0.32);
                    piece(eye,Vec3::new(0.046,0.10,0.105),&art.ivory);
                    piece(eye+Vec3::new(sign*0.021,0.,-0.012),Vec3::new(0.032,0.065,0.062),&art.eye);
                    if species==Species::ReefCrab{
                        for z in [-0.14,0.,0.14]{piece(Vec3::new(sign*0.32,-0.12,z),Vec3::new(0.22,0.10,0.075),&art.fin);}
                        piece(Vec3::new(sign*0.29,0.,-0.27),Vec3::new(0.19,0.19,0.24),skin);
                    }else if !matches!(species,Species::Shellback|Species::GlassRay){
                        piece(Vec3::new(sign*body.x*0.57,-0.04,0.02),Vec3::new(body.x*0.32,0.055,body.z*0.32),&art.ivory);
                    }
                }
                if species==Species::ReefCrab{return;}
                if species==Species::Sawbill{piece(Vec3::new(0.,0.,-0.76),Vec3::new(0.09,0.07,0.41),&art.ivory);}
                piece(Vec3::new(0.,0.,(body.z+tail.z)*0.5-0.025),tail,&art.fin);
            }
            if species==Species::Shellback{
                p.spawn((Mesh3d(art.cube.clone()),MeshMaterial3d(art.fin.clone()),Transform::from_xyz(0.0,0.02,-0.58).with_scale(Vec3::new(0.25,0.24,0.3))));
                for side in [-1.0,1.0] {for z in [-0.28,0.28]{
                    p.spawn((Mesh3d(art.cube.clone()),MeshMaterial3d(art.fin.clone()),Transform::from_xyz(side*0.48,-0.08,z).with_scale(Vec3::new(0.32,0.10,0.25))));
                }}
            } else if species==Species::LanternEel {
                for side in [-1.0,1.0]{
                    p.spawn((Mesh3d(art.cube.clone()),MeshMaterial3d(art.bodies[7].clone()),Transform::from_xyz(side*0.15,0.03,-0.40).with_scale(Vec3::new(0.09,0.10,0.18))));
                }
            } else if species==Species::GlassRay {
                for side in [-1.0,1.0]{
                    p.spawn((Mesh3d(art.cube.clone()),MeshMaterial3d(art.bodies[6].clone()),Transform::from_xyz(side*0.72,-0.01,0.07).with_scale(Vec3::new(0.28,0.08,0.48))));
                }
            } else if species!=Species::RibbonRay {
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

/// Short-range tools cannot pass through rock or a chunk that is not loaded.
fn unobstructed(world:&VoxelWorld,start:Vec3,end:Vec3)->bool {
    let offset=end-start;let steps=(offset.length()*8.0).ceil().max(1.0) as usize;
    (1..=steps).all(|i|!world.solid_for_physics((start+offset*(i as f32/steps as f32)).floor().as_ivec3()))
}
fn compass_hint(world:&VoxelWorld,pos:Vec3)->String {
    let Some(target)=world.nearest_cache(pos) else{return "No undisturbed cache within 240 blocks".into();};
    let delta=target.as_vec3()+Vec3::splat(0.5)-pos;
    let distance=Vec2::new(delta.x,delta.z).length();
    let angle=delta.x.atan2(-delta.z);
    let octant=((angle/ (TAU/8.0)).round() as i32).rem_euclid(8) as usize;
    let direction=["N","NE","E","SE","S","SW","W","NW"][octant];
    let depth=if delta.y< -2.0 {"below"}else if delta.y>2.0 {"above"}else{"level"};
    if distance<2.0 {format!("Cache nearby, {} blocks {}",delta.y.abs().round(),depth)}
    else {format!("Cache {:.0} blocks {}, {} blocks {}",distance,direction,delta.y.abs().round(),depth)}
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
    clock.tool_cooldown=(clock.tool_cooldown-dt).max(0.0);
    let selected=hotbar.block();
    let using_tool=input.action && clock.tool_cooldown<=0.0 && (!hotbar.survival || hotbar.count(selected)>0);
    let mut released=0usize;
    if world.generator==8 && clock.serial==0 && world.sea_level() as f32-pos.y>40. && water_at(&world,pos){
        for (dx,dy,dz) in [(-1.4,0.45,-4.5),(1.15,-0.2,-4.),(0.2,0.7,-6.)]{
            let at=pos+Vec3::new(dx,dy,dz);
            if swim_clear(&world,at)&&swim_clear(&world,at-Vec3::Y){
                spawn_creature(&mut commands,&art,Species::CrownJelly,at,dx+3.);
                released+=1;
            }
        }
        clock.serial=1;
        info!("RIFT jelly bloom count={}",released);
    }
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
            Block::SoundingCompass if using_tool=>{
                hotbar.notice=compass_hint(&world,pos);hotbar.label_timer=6.0;clock.tool_cooldown=0.4;
            }
            Block::FishJar if using_tool && world.generator>=2=>{
                let space=(!hotbar.survival || hotbar.count(Block::WaterJar)<999) && mobs.iter().count()<MAX_MARINE;
                let target=[1.2f32,1.8,2.4].into_iter().map(|d|pos+*camera.forward()*d)
                    .find(|p|swim_clear(&world,*p)&&unobstructed(&world,pos,*p));
                if let Some(p)=target.filter(|_|space) {
                    if hotbar.consume(Block::FishJar) {
                        if hotbar.survival {hotbar.add(Block::WaterJar,1);}
                        spawn_creature(&mut commands,&art,Species::Silverfin,p,0.3);
                        released+=1;hotbar.notice="Released Silverfin".into();
                    }
                }else{hotbar.notice="Aim at clear water; leave room for fish and jar".into();}
                hotbar.label_timer=4.0;clock.tool_cooldown=0.5;
            }
            Block::WaterJar | Block::ReefSpear if using_tool=>{}
            Block::WaterJar | Block::FishJar | Block::ReefSpear | Block::SoundingCompass=>{
                if clock.tool_cooldown<=0.0 {hotbar.notice="Collect this tool first".into();hotbar.label_timer=3.0;}
            }
            _=>{if player.rafting{player.rafting=false;}else{hotbar.notice="Select an owned expedition tool".into();hotbar.label_timer=2.0;}}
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
    if world.generator<2 {return;}
    let submerged=world.submerged(pos);
    let mut attack=None;
    let spear=using_tool && selected==Block::ReefSpear;
    let capture=using_tool && selected==Block::WaterJar;
    let reach=if spear{9.0}else if capture{3.5}else{3.8};
    if input.break_ || spear || capture {
        let mut best=reach;
        for (e,tf,mob) in mobs.iter(){
            if capture && (mob.species!=Species::Silverfin || !hotbar.survival) {continue;}
            let off=tf.translation-pos;let d=off.length();
            if d>0.05&&d<best&&camera.forward().dot(off/d)>0.93
                && water_at(&world,tf.translation)&&unobstructed(&world,pos,tf.translation) {
                // A normal punch still respects the currently selected nearby block.
                let blocked=!spear&&!capture&&selection.hit.is_some_and(|(hit,_)|pos.distance(hit.as_vec3()+Vec3::splat(0.5))+0.2<d);
                if !blocked {best=d;attack=Some(e);}
            }
        }
    }
    if spear || capture {
        clock.tool_cooldown=if spear{0.85}else{0.35};
        if attack.is_none() {hotbar.notice=(if spear{"Aim the tethered spear at a visible creature"}else{"Aim at a nearby Silverfin"}).into();hotbar.label_timer=3.0;}
    }
    // A bounded snapshot provides real schooling without mutable query aliasing.
    let threats:Vec<_>=mobs.iter().filter(|(_,_,m)|m.species==Species::ReefStalker).map(|(_,t,_)|t.translation).collect();
    let school:Vec<_>=mobs.iter().filter(|(_,t,m)|matches!(m.species,Species::Silverfin|Species::Sunscale|Species::Emberfin)&&pos.distance_squared(t.translation)<35.0*35.0)
        .map(|(e,t,m)|(e,t.translation,m.species,m.heading)).collect();
    let mut count=released;let mut predators=0usize;
    for (entity,mut tf,mut mob) in &mut mobs {
        let to_player=pos-tf.translation;let distance=to_player.length();
        if distance>35.0 || !water_at(&world,tf.translation) {commands.entity(entity).despawn_recursive();continue;}
        if attack==Some(entity){
            input.break_=false;
            if capture {
                if !hotbar.survival || hotbar.count(Block::FishJar)<999 {
                    if hotbar.consume(Block::WaterJar) {
                        if hotbar.survival {hotbar.add(Block::FishJar,1);}
                        hotbar.notice="Captured a living Silverfin".into();hotbar.label_timer=4.0;
                        commands.entity(entity).despawn_recursive();continue;
                    }
                }else{hotbar.notice="Fish jar stack full".into();hotbar.label_timer=3.0;}
            }else {
                let cutlass=hotbar.has_selected(Block::Cutlass);
                mob.health-=if spear{8.0}else if cutlass{9.0}else{4.0};
                if spear{hotbar.wear(Block::ReefSpear);}else if cutlass{hotbar.wear(Block::Cutlass);}
            }
            if mob.health<=0.0{
                if hotbar.survival {hotbar.add(Block::Fish,if matches!(mob.species,Species::RibbonRay|Species::Shellback){2}else{1});}
                hotbar.notice=format!("Caught {}",mob.species.name());hotbar.label_timer=3.0;
                commands.entity(entity).despawn_recursive();continue;
            }
        }
        count+=1;if mob.species==Species::ReefStalker{predators+=1;}
        mob.attack_delay=(mob.attack_delay-dt).max(0.0);
        mob.phase=(mob.phase+dt*0.35).rem_euclid(TAU);
        let aggressive=mob.species==Species::ReefStalker && hotbar.survival && submerged && distance<9.0 && unobstructed(&world,tf.translation,pos);
        let evade=mob.species!=Species::ReefStalker && submerged && distance<2.8;
        let mut idle=Vec3::new(mob.phase.cos(),(mob.phase*2.0).sin()*0.22,mob.phase.sin());
        // Fish align with neighbours, approach the school and repel at very close range.
        if matches!(mob.species,Species::Silverfin|Species::Sunscale|Species::Emberfin) {
            let mut center=Vec3::ZERO;let mut align=Vec3::ZERO;let mut separate=Vec3::ZERO;let mut n=0.0f32;
            for &(other,p,kind,heading) in &school{
                if other==entity||kind!=mob.species{continue;}
                let diff=p-tf.translation;let d=diff.length_squared();
                if d<16.0{center+=diff;align+=heading;n+=1.0;}
                if d<0.64&&d>0.0001{separate-=diff/d.max(0.04);}
            }
            if n>0.0{idle=idle*0.5+(center/n)*0.28+(align/n)*0.9+separate*0.5;}
        }
        if mob.species==Species::CrownJelly{idle.y=(mob.phase*3.).sin()*1.8;}
        if mob.species==Species::ReefCrab{
            idle.y=if water_at(&world,tf.translation-Vec3::Y*0.52){-1.2}else{0.};
        }
        let danger=threats.iter().map(|p|tf.translation-*p).filter(|d|d.length_squared()<25.)
            .min_by(|a,b|a.length_squared().total_cmp(&b.length_squared()));
        let flee=mob.species!=Species::ReefStalker && (evade||danger.is_some());
        let target=if aggressive{to_player}else if flee{danger.unwrap_or(-to_player)}else{idle};
        let heading=mob.heading.lerp(target.normalize_or_zero(),(dt*if flee{5.}else{2.}).min(1.)).normalize_or_zero();
        let side=Vec3::new(-heading.z,0.,heading.x);
        let look=if matches!(mob.species,Species::Sawbill|Species::LanternEel){0.78}else{0.43};
        let mut moved=false;
        for dir in [heading,heading+side,heading-side,heading+Vec3::Y,heading-Vec3::Y,side,-side,-heading]{
            let dir=dir.normalize_or_zero();
            let next=tf.translation+(dir*mob.species.speed()*if flee{1.65}else{1.}+Vec3::Y*world.vertical_current(tf.translation)*0.4)*dt;
            if swim_clear(&world,next)&&water_at(&world,next+dir*look){
                tf.translation=next;mob.heading=dir;moved=true;break;
            }
        }
        if !moved{mob.phase+=0.3;mob.heading=-heading;}
        if mob.heading.length_squared()>0.1 {
            let yaw=(-mob.heading.x).atan2(-mob.heading.z);
            let pose=Quat::from_rotation_y(yaw)*Quat::from_rotation_x(mob.heading.y.clamp(-0.55,0.55));
            tf.rotation=tf.rotation.slerp(pose,(dt*9.).min(1.));
            if mob.species==Species::CrownJelly{tf.scale.y=1.+0.09*(mob.phase*7.).sin();}
        }
        if aggressive&&distance<1.3&&mob.attack_delay<=0.0&&unobstructed(&world,tf.translation,pos) {
            vitals.health=(vitals.health-2.0*(1.0-hotbar.protection())).max(0.0);mob.attack_delay=1.8;
        }
    }
    clock.elapsed+=dt;
    if count>=MAX_MARINE || clock.elapsed<0.76{return;}
    clock.elapsed=0.0;clock.serial=clock.serial.wrapping_add(1);
    // Spawn just outside the player's immediate view, but only inside loaded, navigable water.
    let a=hash2(clock.serial as i32,world.seed as i32,132)*TAU;
    let radius=5.0+hash2(clock.serial as i32,world.seed as i32,142)*9.0;
    let x=(pos.x+a.cos()*radius).floor() as i32;let z=(pos.z+a.sin()*radius).floor() as i32;
    let h=world.column_height(x,z);
    if h>world.sea_level()-4{return;}
    let y=(pos.y-1.0).clamp(h as f32+1.8,world.sea_level() as f32-1.2);
    let center=Vec3::new(x as f32+0.5,y,z as f32+0.5);
    if !swim_clear(&world,center){return;}
    let roll=hash2(clock.serial as i32,world.seed as i32,143);
    let species=if h<world.sea_level()-11&&roll<0.16&&predators<MAX_PREDATORS{Species::ReefStalker}
        else if world.generator>=8&&world.sea_level() as f32-y>22.&&roll<0.44{Species::CrownJelly}
        else if world.generator>=8&&roll>0.89{Species::Sawbill}
        else if world.generator>=8&&y-(h as f32)<6.&&roll>0.68{Species::ReefCrab}
        else if world.generator>=8&&roll>0.46&&roll<0.61{Species::Emberfin}
        else if world.generator>=7&&world.sea_level() as f32-y>=26.0&&roll<0.58{Species::LanternEel}
        else if world.generator>=7&&world.sea_level() as f32-y>=26.0{Species::GlassRay}
        else if world.generator>=4&&roll>0.87{Species::Shellback}else if world.generator>=4&&roll>0.73{Species::Needlefish}else if roll<0.22{Species::RibbonRay}else if roll<0.55{Species::Sunscale}else{Species::Silverfin};
    let center=if species==Species::ReefCrab{Vec3::new(center.x,h as f32+1.35,center.z)}else{center};
    let group=if matches!(species,Species::Silverfin|Species::Sunscale|Species::Emberfin){MAX_SPAWN_GROUP}else{1};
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
    fn marine_tools_respect_obstructions() {
        let mut w=fixture();
        let a=Vec3::new(3.5,12.5,8.5);let b=Vec3::new(9.5,12.5,8.5);
        assert!(unobstructed(&w,a,b));
        w.set_block(IVec3::new(6,12,8),Block::Stone);
        assert!(!unobstructed(&w,a,b));
        assert!(!unobstructed(&w,a,Vec3::new(-2.0,12.5,8.5)));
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
