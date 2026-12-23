//! Minimal survival gameplay: inventory recipes, nighttime creatures, combat and respawn.
use bevy::prelude::*;
use crate::{blocks::{Block, hash2}, launch::{LaunchConfig,Recipe}, player::{Hotbar,InitialState,Player,PlayerInput,SpawnPoint,Selection}, sky::TimeOfDay, world::{VoxelWorld,chunk_of}};

#[derive(Resource)]
pub struct Vitals { pub health: f32, pub hunger:f32, pub oxygen:f32, spawn_timer: f32, serial: u32 }
impl Default for Vitals { fn default() -> Self { Self { health:20.0,hunger:20.0,oxygen:20.0,spawn_timer:0.0,serial:0 } } }

#[derive(Component)]
pub struct NightCrawler { health: f32, cooldown:f32, route_timer:f32, waypoint:Vec3 }
#[derive(Resource)]
pub struct CrawlerArt { eyes:Handle<StandardMaterial>,mesh: Handle<Mesh>, mat: Handle<StandardMaterial> }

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
        Recipe::single(39,3,52,1), Recipe::single(40,3,52,1),
        Recipe::single(46,4,47,4), Recipe::single(51,1,8,2),
        Recipe::double(47,2,45,1,49,2),
        Recipe::double(46,2,48,1,49,2),
        Recipe::double(19,2,52,1,54,1),
        Recipe::double(46,3,19,2,53,1),
        Recipe::double(55,1,65,1,56,2),
        Recipe::double(45,1,48,2,49,4),
        Recipe::single(50,4,17,2), Recipe::single(51,2,52,1),
        Recipe::single(50,1,65,4),Recipe::single(39,4,62,2),
        Recipe::double(52,3,51,2,57,1),Recipe::double(51,2,62,1,58,1),
        Recipe::double(60,1,13,1,59,1),Recipe::double(44,4,46,1,61,2),
        Recipe::double(14,3,62,1,63,1),Recipe::single(64,2,46,2),
        Recipe::double(46,3,48,1,66,1), Recipe::double(29,3,63,1,67,1),
        Recipe::double(14,2,62,1,69,1), Recipe::double(16,2,45,1,70,1),
        Recipe::double(63,1,48,1,72,1), Recipe::double(52,2,65,2,73,1),
        Recipe::double(47,3,19,1,74,4), Recipe::single(44,2,75,1),
        // Island progression: basic handles and stone tools from hand gathering;
        // the bench and kiln are physical crafting stations.
        Recipe::single(8,2,76,4),Recipe::single(25,2,76,4),Recipe::single(26,2,76,4),
        Recipe::single(8,4,83,1),Recipe::single(4,8,84,1),
        Recipe::double(4,3,76,2,77,1),Recipe::double(81,3,76,2,78,1),
        Recipe::double(82,3,76,2,79,1),Recipe::double(81,2,76,1,80,1),
        Recipe::double(14,1,13,1,81,1),Recipe::double(19,1,13,1,82,1),
        Recipe::double(5,4,13,1,85,4),Recipe::single(82,4,86,1),
        Recipe::double(31,4,13,1,87,2),Recipe::double(61,2,44,2,88,4),
        Recipe::single(52,3,89,4),Recipe::double(27,4,20,1,90,4),
        Recipe::double(39,3,65,1,91,2),Recipe::double(41,2,42,2,92,4),
        Recipe::single(18,4,93,4),
        // Homestead: cultivate sunlight and water, cook grain, store supplies,
        // establish a camp, then craft stronger defensive equipment.
        Recipe::double(4,2,76,2,94,1),Recipe::single(1,1,95,2),Recipe::single(38,1,95,2),
        Recipe::double(96,3,13,1,97,2),Recipe::double(8,6,82,1,98,1),
        Recipe::double(107,1,13,1,108,1), Recipe::double(109,1,52,1,110,2), Recipe::double(38,3,63,1,111,2),
        Recipe::double(8,2,82,1,112,2), Recipe::double(48,1,46,2,113,2), Recipe::double(16,4,13,1,114,4),Recipe::double(29,4,13,1,115,4),
        // Trailcraft: reversible half blocks and crafted architectural components.
        Recipe::single(8,1,124,2),Recipe::single(27,1,125,2),Recipe::single(47,1,126,2),
        Recipe::single(6,1,127,2),Recipe::single(18,2,128,2),
        Recipe::single(86,2,129,4),Recipe::single(85,2,130,4),
        Recipe::double(36,2,13,1,131,4),Recipe::double(45,1,49,1,132,2),
        // Harbor: timber and mineral variants can use the same equipment progression.
        Recipe::single(25,4,83,1),Recipe::single(26,4,83,1),
        Recipe::single(51,4,83,1),Recipe::single(27,8,84,1),
        Recipe::double(25,6,82,1,98,1),Recipe::double(26,6,82,1,98,1),
        Recipe::single(29,4,115,2),Recipe::single(18,2,93,2),
        Recipe::double(25,2,82,1,112,2),Recipe::double(26,2,82,1,112,2),
        Recipe::double(7,3,63,1,100,1),
        Recipe::double(52,3,62,1,99,1),Recipe::double(52,5,62,2,100,1),
        Recipe::double(81,5,62,2,101,1),Recipe::double(9,4,13,1,102,4),

    ]);
    list
}

pub fn setup(mut commands: Commands, init: Res<InitialState>, mut vitals: ResMut<Vitals>,
    mut meshes: ResMut<Assets<Mesh>>, mut materials: ResMut<Assets<StandardMaterial>>,mut images:ResMut<Assets<Image>>) {
    vitals.health=init.health;vitals.hunger=init.hunger;
    commands.insert_resource(CrawlerArt {
        eyes:materials.add(StandardMaterial{base_color:Color::srgb(1.,0.56,0.12),unlit:true,..default()}),mesh:meshes.add(Cuboid::new(1.0,1.0,1.0)),
        mat:materials.add(StandardMaterial{base_color_texture:Some(crate::pelt::coat(&mut images,3)),base_color:Color::srgb(0.52,0.34,0.64),unlit:true,..default()})
    });
}
fn clear_path(world:&VoxelWorld,a:Vec3,b:Vec3)->bool{
    let offset=b-a;let count=(offset.length()*8.).ceil().max(1.) as usize;
    (1..count).all(|i|!world.solid_for_physics((a+offset*(i as f32/count as f32)).floor().as_ivec3()))
}
fn ground(world:&VoxelWorld,x:i32,z:i32)->Option<f32> {
    if !world.chunks.contains_key(&chunk_of(IVec3::new(x,0,z))){return None;}
    for y in (1..world.height_limit()-2).rev() {
        if world.get(IVec3::new(x,y,z)).is_solid()
            && world.get(IVec3::new(x,y+1,z))==Block::Air
            && world.get(IVec3::new(x,y+2,z))==Block::Air {
            return Some(y as f32+1.0);
        }
    }
    None
}
// Bounded breadth-first search. Carry only the first step of each route.
fn waypoint(world:&VoxelWorld,from:Vec3,to:Vec3)->Vec3{
    let start=(from-Vec3::Y*0.55).floor().as_ivec3();
    let goal=to.floor().as_ivec3();
    let score=|p:IVec3|(p.x-goal.x).abs()+(p.z-goal.z).abs();
    let mut seen=std::collections::HashSet::from([start]);
    let mut queue=std::collections::VecDeque::from([(start,start)]);
    let mut best=(score(start),start);
    while let Some((cell,first))=queue.pop_front(){
        if score(cell)<best.0{best=(score(cell),first);}
        if best.0==0||seen.len()>=128{break;}
        for dir in [IVec3::X,-IVec3::X,IVec3::Z,-IVec3::Z]{
            let mut q=cell+dir;
            let Some(y)=crate::wildlife::walk_floor(world,q.x,q.z,cell.y)else{continue;};
            q.y=y as i32;
            if (q.y-cell.y).abs()>1||!seen.insert(q){continue;}
            queue.push_back((q,if cell==start{q}else{first}));
        }
    }
    best.1.as_vec3()+Vec3::new(0.5,0.675,0.5)
}
#[cfg(test)]
#[test]
fn crawler_routes_around_two_high_wall(){
    let mut w=VoxelWorld::new(9,8);
    w.chunks.insert(IVec2::ZERO,vec![Block::Air;256*w.height_limit() as usize]);
    for x in 1..10{for z in 1..10{w.set_block(IVec3::new(x,80,z),Block::Stone);}}
    for z in 4..=6{for y in 81..=82{w.set_block(IVec3::new(5,y,z),Block::Stone);}}
    let next=waypoint(&w,Vec3::new(4.5,81.675,5.5),Vec3::new(7.5,82.62,5.5));
    assert_eq!(next.x,4.5);assert_eq!((next.z-5.5).abs(),1.);
}
pub fn tick(mut commands:Commands,time:Res<Time>,tod:Res<TimeOfDay>,
    world:Res<VoxelWorld>,art:Res<CrawlerArt>,spawn:Res<SpawnPoint>,
    mut vitals:ResMut<Vitals>,mut hotbar:ResMut<Hotbar>,mut input:ResMut<PlayerInput>,
    selection:Res<Selection>,mut player:Query<(&mut Transform,&mut Player)>,
    mut enemies:Query<(Entity,&mut Transform,&mut NightCrawler),Without<Player>>) {
    if !hotbar.survival {return;}
    let Ok((mut camera,mut p))=player.get_single_mut() else {return;};
    let dt=time.delta_secs().min(0.05);
    let submerged=world.submerged(camera.translation);
    // An air bell is a reusable stationary breathing point, not global immunity.
    let cell=camera.translation.floor().as_ivec3();
    let near_bell=submerged && (-2i32..=2).any(|x|(-2i32..=2).any(|z|(-1i32..=1).any(|y|{
        let p=cell+IVec3::new(x,y,z);world.get(p)==Block::AirBell &&
        camera.translation.distance_squared(p.as_vec3()+Vec3::splat(0.5))<6.25
    })));
    let drain=if hotbar.count(Block::DiveMask)>0 {0.55}else{1.5};
    vitals.oxygen=(vitals.oxygen+if submerged && !near_bell && world.vertical_current(camera.translation)<=0.0 {-drain*dt} else {7.0*dt}).clamp(0.0,20.0);
    let moving=input.move_axis.length()>0.15;
    vitals.hunger=(vitals.hunger-dt*(if moving&&input.sprint {0.10} else if moving {0.035} else {0.012})).max(0.0);
    if input.action&&hotbar.has_selected(Block::Bandage)&&vitals.health<20.0{
        if hotbar.consume(Block::Bandage){vitals.health=(vitals.health+4.0).min(20.0);hotbar.notice="Applied field wrap (+4 health)".into();hotbar.label_timer=3.0;input.action=false;}
    }
    if input.eat && vitals.hunger<20.0 {
        for (food,restore) in [(Block::Roast,10.0),(Block::BerryPreserve,7.0),(Block::RawGame,3.0),(Block::Flatbread,9.0),(Block::KelpCake,8.0),(Block::DriedFish,7.0),(Block::Fish,4.0),(Block::BerryBush,5.0),(Block::Kelp,2.0)] {
            if hotbar.consume(food) {
                vitals.hunger=(vitals.hunger+restore).min(20.0);
                hotbar.notice=format!("Ate {} (+{} food)",food.name(),restore);hotbar.label_timer=3.0;break;
            }
        }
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
            if d<3.5 && d>0.01 && d<block_distance+0.2 && camera.forward().dot(offset/d)>0.92 && clear_path(&world,camera.translation,tf.translation)
                && attack.map(|(_,best)|d<best).unwrap_or(true) {attack=Some((entity,d));}
        }
    }
    let mut alive=0usize;
    for (entity,mut tf,mut mob) in &mut enemies {
        let offset=camera.translation-tf.translation;
        let distance=offset.length();
        if !night || distance>40.0 {commands.entity(entity).despawn_recursive();continue;}
        if attack.map(|(target,_)|target==entity).unwrap_or(false) {
            input.break_=false;let cutlass=hotbar.has_selected(Block::Cutlass);mob.health-=if cutlass{9.0}else{4.0};if cutlass{hotbar.wear(Block::Cutlass);}
            if mob.health<=0.0 { hotbar.add(Block::Moss,2); commands.entity(entity).despawn_recursive();continue; }
        }
        alive+=1;
        mob.cooldown=(mob.cooldown-dt).max(0.0);
        let horizontal=Vec3::new(offset.x,0.0,offset.z);
        if horizontal.length()>1.15 {
            mob.route_timer-=dt;
            if mob.route_timer<=0.{
                mob.waypoint=waypoint(&world,tf.translation,camera.translation);
                mob.route_timer=0.38;
            }
            let delta=(mob.waypoint-tf.translation)*Vec3::new(1.,0.,1.);
            let step=delta.clamp_length_max(dt*2.);
            let next=tf.translation+step;
            let near=(tf.translation.y-0.675).round() as i32;
            if let Some(y)=crate::wildlife::walk_floor(&world,next.x.floor() as i32,next.z.floor() as i32,near){
                if (y-near as f32).abs()<=1.05{tf.translation=Vec3::new(next.x,y+0.675,next.z);}
            }
            if step.length_squared()>0.00001{tf.rotation=tf.rotation.slerp(Quat::from_rotation_y((-step.x).atan2(-step.z)),dt*10.);}
        }
        if distance<1.65 && mob.cooldown<=0.0 && clear_path(&world,tf.translation,camera.translation) {vitals.health=(vitals.health-2.0*(1.0-hotbar.protection())).max(0.0);mob.cooldown=1.2;}
    }
    if vitals.health<=0.0 {
        let mut destination=spawn.0;
        let feet=destination.floor().as_ivec3();
        if world.chunks.contains_key(&chunk_of(feet))&&(world.get(feet).is_solid()||world.get(feet+IVec3::Y).is_solid()||!world.get(feet-IVec3::Y).is_solid()){
            destination=world.find_spawn();
        }
        camera.translation=destination+Vec3::Y*1.62;p.vel=Vec3::ZERO;p.flying=false;p.rafting=false;
        vitals.health=20.0;vitals.hunger=20.0;vitals.oxygen=20.0; for (e,_,_) in &mut enemies {commands.entity(e).despawn_recursive();}return;
    }
    vitals.spawn_timer+=dt;
    if night && alive<6 && vitals.spawn_timer>=5.0{
        vitals.spawn_timer=0.0;vitals.serial=vitals.serial.wrapping_add(1);
        let a=hash2(vitals.serial as i32,world.seed as i32,11)*std::f32::consts::TAU;
        let x=(camera.translation.x+a.cos()*12.0).floor() as i32;
        let z=(camera.translation.z+a.sin()*12.0).floor() as i32;
        if let Some(y)=ground(&world,x,z) {
            let cell=IVec3::new(x,y as i32,z);
            let lit=(-5i32..=5).any(|dx|(-5i32..=5).any(|dz|(-2i32..=3).any(|dy|dx*dx+dy*dy+dz*dz<=25&&world.get(cell+IVec3::new(dx,dy,dz)).is_luminous())));
            if lit{return;}
            commands.spawn((Transform::from_xyz(x as f32+0.5,y+0.675,z as f32+0.5),
                Visibility::Inherited,NightCrawler{health:12.0,cooldown:0.0,route_timer:0.,waypoint:Vec3::ZERO})).with_children(|parent|{
                for sign in [-1.,1.]{
                    parent.spawn((Mesh3d(art.mesh.clone()),MeshMaterial3d(art.eyes.clone()),Transform::from_xyz(sign*0.125,0.57,-0.267).with_scale(Vec3::new(0.12,0.052,0.035))));
                }
                for (at,scale) in [(Vec3::new(0.,0.05,0.),Vec3::new(0.65,0.66,0.45)),
                    (Vec3::new(0.,0.56,0.),Vec3::new(0.52,0.43,0.52)),
                    (Vec3::new(-0.41,0.04,0.05),Vec3::new(0.17,0.67,0.22)),
                    (Vec3::new(0.41,0.04,0.05),Vec3::new(0.17,0.67,0.22)),
                    (Vec3::new(-0.17,-0.43,0.),Vec3::new(0.24,0.52,0.29)),
                    (Vec3::new(0.17,-0.43,0.),Vec3::new(0.24,0.52,0.29))] {
                    parent.spawn((Mesh3d(art.mesh.clone()),MeshMaterial3d(art.mat.clone()),Transform::from_translation(at).with_scale(scale)));
                }
            });
        }
    }
}


#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn all_builtin_recipes_valid_and_aquatic_progression(){
        let recipes=recipes(&LaunchConfig::default());
        for r in &recipes{
            for id in [r.input,r.output]{assert!(id>0 && (id as usize)<crate::blocks::BLOCK_COUNT && id!=10&&id!=11);}
            assert_ne!(r.input,r.output);
            if let Some((id,c))=r.extra{assert_ne!(id,r.input);assert_ne!(id,r.output);assert!(c>0);}
        }
        let mut h=Hotbar{survival:true,recipes,..Default::default()};
        h.page=5;h.select(4); // Woven reed
        assert_eq!(h.block(),Block::WovenReed);
        h.add(Block::WovenReed,3);h.add(Block::Driftwood,2);
        h.craft();assert_eq!(h.count(Block::Raft),1);assert_eq!(h.count(Block::Driftwood),0);
        h.page=6;h.select(3); // Soaked sponge
        assert_eq!(h.block(),Block::WetSponge);
        h.add(Block::WetSponge,1);h.add(Block::Coal,1);h.craft();assert_eq!(h.count(Block::Sponge),1);
    }
}
