//! Original land ecology: bounded ambient creatures, ground-aware wandering and hunting.
use bevy::prelude::*;
use crate::{blocks::{Block,hash2},player::{Hotbar,Player,PlayerInput,Selection},world::{VoxelWorld,chunk_of}};
const MAX_WILDLIFE:usize=8;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
enum Kind{Reedrunner,Mossback}
#[derive(Component)]
pub struct Grazer{kind:Kind,health:f32,heading:f32,phase:f32}
#[derive(Resource)]
pub struct WildlifeArt{cube:Handle<Mesh>,reed:Handle<StandardMaterial>,moss:Handle<StandardMaterial>,dark:Handle<StandardMaterial>,light:Handle<StandardMaterial>}
#[derive(Resource,Default)]
pub struct WildlifeClock{time:f32,serial:u32}
pub fn setup(mut commands:Commands,mut meshes:ResMut<Assets<Mesh>>,mut mats:ResMut<Assets<StandardMaterial>>){
    let mut mat=|c:Color|mats.add(StandardMaterial{base_color:c,unlit:true,..default()});
    commands.insert_resource(WildlifeArt{cube:meshes.add(Cuboid::new(1.,1.,1.)),reed:mat(Color::srgb(0.72,0.50,0.28)),moss:mat(Color::srgb(0.40,0.53,0.30)),dark:mat(Color::srgb(0.18,0.20,0.16)),light:mat(Color::srgb(0.87,0.78,0.57))});
}
/// Search only nearby walkable, dry cells. Never teleport across cliffs or into unloaded chunks.
fn walk_floor(world:&VoxelWorld,x:i32,z:i32,near:i32)->Option<f32>{
    if !world.chunks.contains_key(&chunk_of(IVec3::new(x,0,z))){return None}
    [0,1,-1,-2].into_iter().find_map(|dy|{
        let y=near+dy;let p=IVec3::new(x,y,z);
        (y>0&&y<world.height_limit()-2&&world.get(p-IVec3::Y).is_solid()&&world.get(p)==Block::Air&&world.get(p+IVec3::Y)==Block::Air).then_some(y as f32)
    })
}
fn can_see(world:&VoxelWorld,a:Vec3,b:Vec3)->bool{
    let d=b-a;let n=(d.length()*6.0).ceil().max(1.0) as usize;
    (1..n).all(|i|!world.solid_for_physics((a+d*(i as f32/n as f32)).floor().as_ivec3()))
}
fn spawn(commands:&mut Commands,art:&WildlifeArt,kind:Kind,p:Vec3,heading:f32){
    let reed=kind==Kind::Reedrunner;
    let body=if reed{art.reed.clone()}else{art.moss.clone()};
    let body_y=if reed{0.75}else{0.48};let leg=if reed{0.54}else{0.30};
    commands.spawn((Transform::from_translation(p).with_rotation(Quat::from_rotation_y(heading)),Visibility::Inherited,
        Grazer{kind,health:if reed{9.0}else{14.0},heading,phase:heading})).with_children(|parent|{
        let mut piece=|at:Vec3,size:Vec3,mat:Handle<StandardMaterial>|{parent.spawn((Mesh3d(art.cube.clone()),MeshMaterial3d(mat),Transform::from_translation(at).with_scale(size)));};
        // Two original silhouettes with a head, articulated legs, muzzle, eyes and ears.
        piece(Vec3::new(0.,body_y,0.),Vec3::new(0.56,if reed{0.48}else{0.62},if reed{1.0}else{1.20}),body.clone());
        for x in [-0.22,0.22]{for z in [-0.34,0.34]{
            piece(Vec3::new(x,leg/2.,z),Vec3::new(0.16,leg,0.19),art.dark.clone());
        }}
        piece(Vec3::new(0.,body_y+0.14,-0.58),Vec3::new(0.40,0.42,0.42),body.clone());
        piece(Vec3::new(0.,body_y+0.02,-0.84),Vec3::new(0.31,0.21,0.21),art.light.clone());
        for x in [-0.16,0.16]{
            piece(Vec3::new(x,body_y+0.30,-0.59),Vec3::new(0.12,if reed{0.29}else{0.13},0.14),art.light.clone());
            piece(Vec3::new(x,body_y+0.18,-0.77),Vec3::new(0.075,0.075,0.045),art.dark.clone());
        }
        piece(Vec3::new(0.,body_y+0.13,0.59),Vec3::new(0.18,0.21,0.24),art.light.clone());
    });
}
pub fn tick(mut commands:Commands,time:Res<Time>,world:Res<VoxelWorld>,art:Res<WildlifeArt>,mut clock:ResMut<WildlifeClock>,
    mut input:ResMut<PlayerInput>,mut hotbar:ResMut<Hotbar>,selection:Res<Selection>,player:Query<&Transform,With<Player>>,
    mut mobs:Query<(Entity,&mut Transform,&mut Grazer),Without<Player>>){
    if world.generator<5{return}
    let Ok(cam)=player.get_single()else{return};
    let dt=time.delta_secs().min(0.05);let eye=cam.translation;
    let block_distance=selection.hit.map(|(p,_)|eye.distance(p.as_vec3()+Vec3::splat(0.5))).unwrap_or(5.);
    let mut target=None;let mut nearest=block_distance.min(3.5)+0.15;
    if input.break_&&hotbar.survival{
        for (e,t,_) in &mobs{
            let center=t.translation+Vec3::Y*0.6;let d=center-eye;let len=d.length();
            if len<nearest&&len>0.01&&cam.forward().dot(d/len)>0.88&&can_see(&world,eye,center){target=Some(e);nearest=len;}
        }
    }
    let mut count=0;
    for (e,mut t,mut g) in &mut mobs{
        let distance=t.translation.distance(eye);
        if distance>40.0{commands.entity(e).despawn_recursive();continue}
        if target==Some(e){
            input.break_=false;
            let cutlass=hotbar.has_selected(Block::Cutlass);g.health-=if cutlass{8.0}else{3.0};if cutlass{hotbar.wear(Block::Cutlass);}
            if g.health<=0.0 {
                hotbar.add(Block::RawGame,if g.kind==Kind::Mossback{3}else{2});hotbar.add(Block::Hide,1);
                hotbar.notice="Collected game and hide".into();hotbar.label_timer=3.0;commands.entity(e).despawn_recursive();continue
            }
        }
        count+=1;g.phase+=dt;
        let away=t.translation-eye;
        if distance<5.0 {
            g.heading=(-away.x).atan2(-away.z);
        }else if g.phase>3.2{
            g.phase=0.0;g.heading+=0.9*(hash2(t.translation.x.floor() as i32,t.translation.z.floor() as i32,world.seed^6501)-0.5);
        }
        let speed=if distance<5.0{2.2}else{0.75};
        let direction=Vec3::new(-g.heading.sin(),0.,-g.heading.cos());
        let next=t.translation+direction*speed*dt;
        if let Some(y)=walk_floor(&world,next.x.floor() as i32,next.z.floor() as i32,t.translation.y.round() as i32){
            t.translation=Vec3::new(next.x,y,next.z);t.rotation=Quat::from_rotation_y(g.heading);
        }else{g.heading+=1.4;}
    }
    clock.time+=dt;if clock.time<3.0||count>=MAX_WILDLIFE{return}
    clock.time=0.0;clock.serial=clock.serial.wrapping_add(1);
    let a=hash2(clock.serial as i32,world.seed as i32,8332)*std::f32::consts::TAU;
    let r=12.0+hash2(clock.serial as i32,world.seed as i32,8333)*9.0;
    let x=(eye.x+a.cos()*r).floor() as i32;let z=(eye.z+a.sin()*r).floor() as i32;
    let surface=world.column_height(x,z);if surface<=world.sea_level()|| (surface as f32-eye.y).abs()>12.0{return}
    let Some(y)=walk_floor(&world,x,z,surface+1)else{return};
    if !matches!(world.get(IVec3::new(x,y as i32-1,z)),Block::Grass|Block::Moss|Block::Dirt|Block::PackedSnow){return}
    let kind=if hash2(x,z,world.seed^8334)<0.5{Kind::Reedrunner}else{Kind::Mossback};
    spawn(&mut commands,&art,kind,Vec3::new(x as f32+0.5,y,z as f32+0.5),a);
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn floor_rejects_water_and_unloaded_chunks(){
      let mut w=VoxelWorld::new(1,5);w.chunks.insert(IVec2::ZERO,vec![Block::Air;(16*16*w.height_limit()) as usize]);
      let p=IVec3::new(3,80,3);
      w.set_block(p-IVec3::Y,Block::Grass);assert_eq!(walk_floor(&w,3,3,80),Some(80.0));
      w.set_block(p,Block::Water);assert_eq!(walk_floor(&w,3,3,80),None);
      assert_eq!(walk_floor(&w,32,32,80),None);
    }
}
