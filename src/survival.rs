//! Minimal survival gameplay: inventory recipes, nighttime creatures, combat and respawn.
use bevy::prelude::*;
use crate::{blocks::{Block, hash2}, launch::{LaunchConfig,Recipe}, player::{Hotbar,InitialState,Player,PlayerInput,SpawnPoint,Selection}, sky::TimeOfDay, world::{VoxelWorld,HEIGHT,chunk_of}};

#[derive(Resource)]
pub struct Vitals { pub health: f32, pub hunger:f32, pub oxygen:f32, spawn_timer: f32, serial: u32 }
impl Default for Vitals { fn default() -> Self { Self { health:20.0,hunger:20.0,oxygen:20.0,spawn_timer:0.0,serial:0 } } }

#[derive(Component)]
pub struct NightCrawler { health: f32, cooldown:f32 }
#[derive(Resource)]
pub struct CrawlerArt { mesh: Handle<Mesh>, mat: Handle<StandardMaterial> }

pub fn recipes(config: &LaunchConfig) -> Vec<Recipe> {
    let mut list=config.recipes.clone();
    list.extend([
        Recipe::single(6,1,8,4), Recipe::single(21,1,25,4), Recipe::single(23,1,26,4),
        Recipe::single(4,4,27,2), Recipe::single(4,4,3,2), Recipe::single(5,4,17,1),
        Recipe::single(17,4,28,4), Recipe::single(16,4,9,1), Recipe::single(16,2,36,2),
        Recipe::single(3,4,18,2), Recipe::single(12,4,35,2), Recipe::single(35,2,34,1),
        Recipe::single(30,4,27,2), Recipe::single(29,4,18,2), Recipe::single(15,4,4,2),
        Recipe::double(8,2,13,1,37,2), Recipe::double(25,2,13,1,37,2),
        Recipe::double(26,2,13,1,37,2), Recipe::double(27,2,32,1,37,2),
        Recipe::double(3,2,16,1,36,2), Recipe::double(28,2,33,1,37,3),
    ]);
    list
}

pub fn setup(mut commands: Commands, init: Res<InitialState>, mut vitals: ResMut<Vitals>,
    mut meshes: ResMut<Assets<Mesh>>, mut materials: ResMut<Assets<StandardMaterial>>) {
    vitals.health=init.health;vitals.hunger=init.hunger;
    commands.insert_resource(CrawlerArt {
        mesh:meshes.add(Cuboid::new(0.8,1.35,0.8)),
        mat:materials.add(StandardMaterial{base_color:Color::srgb(0.30,0.21,0.37),unlit:true,..default()})
    });
}
fn ground(world:&VoxelWorld,x:i32,z:i32)->Option<f32> {
    if !world.chunks.contains_key(&chunk_of(IVec3::new(x,0,z))){return None;}
    for y in (1..HEIGHT-2).rev() {
        if world.get(IVec3::new(x,y,z)).is_solid()
            && world.get(IVec3::new(x,y+1,z))==Block::Air
            && world.get(IVec3::new(x,y+2,z))==Block::Air {
            return Some(y as f32+1.0);
        }
    }
    None
}
pub fn tick(mut commands:Commands,time:Res<Time>,tod:Res<TimeOfDay>,
    world:Res<VoxelWorld>,art:Res<CrawlerArt>,spawn:Res<SpawnPoint>,
    mut vitals:ResMut<Vitals>,mut hotbar:ResMut<Hotbar>,mut input:ResMut<PlayerInput>,
    selection:Res<Selection>,mut player:Query<(&mut Transform,&mut Player)>,
    mut enemies:Query<(Entity,&mut Transform,&mut NightCrawler),Without<Player>>) {
    if !hotbar.survival {return;}
    let Ok((mut camera,mut p))=player.get_single_mut() else {return;};
    let dt=time.delta_secs().min(0.05);
    let submerged=world.get(camera.translation.floor().as_ivec3())==Block::Water;
    vitals.oxygen=(vitals.oxygen+if submerged {-1.5*dt} else {7.0*dt}).clamp(0.0,20.0);
    let moving=input.move_axis.length()>0.15;
    vitals.hunger=(vitals.hunger-dt*(if moving&&input.sprint {0.10} else if moving {0.035} else {0.012})).max(0.0);
    if input.eat && vitals.hunger<20.0 && hotbar.consume(Block::BerryBush) {
        vitals.hunger=(vitals.hunger+5.0).min(20.0);hotbar.notice="Ate berries · restored 5 food".into();hotbar.label_timer=3.0;
    }
    if vitals.oxygen<=0.0 || vitals.hunger<=0.0 {vitals.health=(vitals.health-0.8*dt).max(0.0);}
    else if vitals.hunger>17.0 && vitals.health<20.0 {vitals.health=(vitals.health+0.25*dt).min(20.0);vitals.hunger=(vitals.hunger-0.04*dt).max(0.0);}
    let night=tod.0>0.54 && tod.0<0.96;
    let mut attack:Option<(Entity,f32)>=None;
    if input.break_ {
        let block_distance=selection.hit.map(|(hit,_)|camera.translation.distance(hit.as_vec3()+Vec3::splat(0.5))).unwrap_or(6.0);
        for (entity,tf,_) in enemies.iter() {
            let offset=tf.translation-camera.translation;
            let d=offset.length();
            if d<3.5 && d>0.01 && d<block_distance+0.2 && camera.forward().dot(offset/d)>0.92
                && attack.map(|(_,best)|d<best).unwrap_or(true) {attack=Some((entity,d));}
        }
    }
    let mut alive=0usize;
    for (entity,mut tf,mut mob) in &mut enemies {
        let offset=camera.translation-tf.translation;
        let distance=offset.length();
        if !night || distance>40.0 {commands.entity(entity).despawn();continue;}
        if attack.map(|(target,_)|target==entity).unwrap_or(false) {
            input.break_=false; mob.health-=4.0;
            if mob.health<=0.0 { hotbar.add(Block::Moss,2); commands.entity(entity).despawn();continue; }
        }
        alive+=1;
        mob.cooldown=(mob.cooldown-dt).max(0.0);
        let horizontal=Vec3::new(offset.x,0.0,offset.z);
        if horizontal.length()>1.15 {
            let next=tf.translation+horizontal.normalize_or_zero()*dt*2.0;
            if let Some(y)=ground(&world,next.x.floor() as i32,next.z.floor() as i32) {
                let center=y+0.675;
                if (center-tf.translation.y).abs()<=1.05 {tf.translation=Vec3::new(next.x,center,next.z);}
            }
        }
        if distance<1.65 && mob.cooldown<=0.0 {vitals.health=(vitals.health-2.0).max(0.0);mob.cooldown=1.2;}
    }
    if vitals.health<=0.0 {
        camera.translation=spawn.0+Vec3::Y*1.62;p.vel=Vec3::ZERO;p.flying=false;
        vitals.health=20.0;vitals.hunger=20.0;vitals.oxygen=20.0; for (e,_,_) in &mut enemies {commands.entity(e).despawn();}return;
    }
    vitals.spawn_timer+=dt;
    if night && alive<6 && vitals.spawn_timer>=5.0{
        vitals.spawn_timer=0.0;vitals.serial=vitals.serial.wrapping_add(1);
        let a=hash2(vitals.serial as i32,world.seed as i32,11)*std::f32::consts::TAU;
        let x=(camera.translation.x+a.cos()*12.0).floor() as i32;
        let z=(camera.translation.z+a.sin()*12.0).floor() as i32;
        if let Some(y)=ground(&world,x,z) {
            commands.spawn((Mesh3d(art.mesh.clone()),MeshMaterial3d(art.mat.clone()),
                Transform::from_xyz(x as f32+0.5,y+0.675,z as f32+0.5),
                NightCrawler{health:12.0,cooldown:0.0}));
        }
    }
}

