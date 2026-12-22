//! Original farming, persistent storage, and camp mechanics.
use bevy::prelude::*;
use crate::{blocks::{Block,HOTBAR},player::{Hotbar,Player,PlayerInput,Selection,SpawnPoint},sky::TimeOfDay,world::{chunk_of,DirtyChunks,VoxelWorld}};

const STORAGE_TYPES:usize=9;
const STORAGE_STACK:u16=99;
const TRANSFER:u16=10;
fn notify(h:&mut Hotbar,msg:impl Into<String>){h.notice=msg.into();h.label_timer=4.0;}
pub fn storable(id:u8)->bool{HOTBAR.contains(&Block::from_u8(id))}
/// Move at most ten units, never create a stack if the container is full.
fn deposit(h:&mut Hotbar,slots:&mut Vec<(u8,u16)>,b:Block)->u16{
    if !h.survival||!storable(b as u8){return 0}
    let old=slots.iter().position(|&(id,_)|id==b as u8);
    if old.is_none()&&slots.len()>=STORAGE_TYPES{return 0}
    let count=old.map(|i|slots[i].1).unwrap_or(0);
    // Worn active tool remains with its owner; only unused spare tools may be stored.
    let damaged=h.durability(b).is_some_and(|(left,max)|left<max);
    let available=h.count(b).saturating_sub(damaged as u16);
    let n=available.min(TRANSFER).min(STORAGE_STACK.saturating_sub(count));
    if n==0{return 0}
    h.inventory[b as usize]-=n;
    if h.count(b)==0&&h.equipped==Some(b){h.equipped=None;}
    if let Some(i)=old{slots[i].1+=n}else{slots.push((b as u8,n))}
    n
}
fn withdraw(h:&mut Hotbar,slots:&mut Vec<(u8,u16)>,b:Block)->u16{
    if !h.survival{return 0}
    let Some(i)=slots.iter().position(|&(id,_)|id==b as u8)else{return 0};
    let n=slots[i].1.min(TRANSFER).min(999u16.saturating_sub(h.count(b)));
    if n==0{return 0}
    h.add(b,n);slots[i].1-=n;
    if slots[i].1==0{slots.remove(i);}
    n
}
fn harvest(h:&mut Hotbar,b:Block)->bool{
    if !h.survival{return true}
    let grain=if b==Block::CropRipe{3}else{0};
    let seeds=if b==Block::CropRipe{2}else{1};
    if h.count(Block::Grain)>999-grain||h.count(Block::SeedPouch)>999-seeds{return false}
    h.add(Block::Grain,grain);h.add(Block::SeedPouch,seeds);true
}
fn irrigated(world:&VoxelWorld,p:IVec3)->bool{
    (-4i32..=4).any(|dx|(-4i32..=4).any(|dz|dx.abs()+dz.abs()<=4&&[0,-1].iter().any(|&dy|world.get(p+IVec3::new(dx,dy,dz)).is_water())))
}
fn open_sky(world:&VoxelWorld,p:IVec3)->bool{
    (p.y+1..world.height_limit()).all(|y|!world.get(IVec3::new(p.x,y,p.z)).is_solid())
}
fn advance_crop(world:&VoxelWorld,p:IVec3)->Option<Block>{
    if world.get(p-IVec3::Y)!=Block::TilledEarth{return None}
    if !irrigated(world,p)||!open_sky(world,p){return None}
    match world.get(p){Block::CropShoot=>Some(Block::CropYoung),Block::CropYoung=>Some(Block::CropRipe),_=>None}
}
pub fn growth(time:Res<Time>,tod:Res<TimeOfDay>,player:Query<&Transform,With<Player>>,mut tick:Local<f32>,
    mut world:ResMut<VoxelWorld>,mut dirty:ResMut<DirtyChunks>){
    *tick+=time.delta_secs().min(0.25);
    if *tick<8.0{return}*tick=0.0;
    // Grow by daylight. Only loaded chunks close to the player are inspected;
    // crop stages, not wall-clock timers, are persisted.
    if !(0.03..0.53).contains(&tod.0){return}
    let Ok(t)=player.get_single()else{return};
    let center=chunk_of(t.translation.floor().as_ivec3());
    let mut candidates=Vec::new();
    for dz in -1..=1{for dx in -1..=1{
        let c=center+IVec2::new(dx,dz);
        if !world.chunks.contains_key(&c){continue}
        if let Some(edits)=world.edits.get(&c){
            for (&p,&b) in edits{
                if matches!(b,Block::CropShoot|Block::CropYoung){candidates.push(p);}
            }
        }
    }}
    candidates.sort_unstable_by_key(|p|((*p-t.translation.floor().as_ivec3()).length_squared(),p.x,p.y,p.z));
    for p in candidates.into_iter().filter_map(|p|advance_crop(&world,p).map(|b|(p,b))).take(12).collect::<Vec<_>>(){
        dirty.0.extend(world.set_block(p.0,p.1));
    }
}

/// Intercept contextual actions before marine tools and regular block interaction.
pub fn interact(mut input:ResMut<PlayerInput>,mut h:ResMut<Hotbar>,selection:Res<Selection>,
    mut world:ResMut<VoxelWorld>,mut dirty:ResMut<DirtyChunks>,mut spawn:ResMut<SpawnPoint>){
    let selected=h.block();
    let Some((pos,_))=selection.hit else {
        if input.action&&matches!(selected,Block::ReedVest|Block::IronVest){input.action=false;equip(&mut h);}
        return
    };
    let target=world.get(pos);
    if target==Block::SupplyCrate{
        if input.break_&&world.storage.get(&pos).is_some_and(|s|!s.is_empty()){
            input.break_=false;notify(&mut h,"Empty the crate before breaking it.");return
        }
        if input.action||input.craft{
            let putting=input.action;input.action=false;input.craft=false;
            if !h.survival{notify(&mut h,"Storage transfers are available in survival.");return}
            let slots=world.storage.entry(pos).or_default();
            let n=if putting{deposit(&mut h,slots,selected)}else{withdraw(&mut h,slots,selected)};
            let still=slots.iter().find(|&&(id,_)|id==selected as u8).map(|&(_,n)|n).unwrap_or(0);
            let kinds=slots.len();if slots.is_empty(){world.storage.remove(&pos);}
            let verb=if putting{"Stored"}else{"Retrieved"};
            notify(&mut h,format!("{verb} {n} {} | {} stored | {kinds}/9 types",selected.name(),still));return
        }
    }
    if input.break_&&target.is_crop(){
        input.break_=false;
        if harvest(&mut h,target){
            dirty.0.extend(world.set_block(pos,Block::Air));
            notify(&mut h,if target==Block::CropRipe{"Harvested sungrain and seeds"}else{"Recovered seeds"});
        }else{notify(&mut h,"Make room for the harvest.")}
        return
    }
    if input.break_&&target==Block::TilledEarth{
        // Harvest the crop first to prevent floating crops or destroyed produce.
        if world.get(pos+IVec3::Y).is_crop(){input.break_=false;notify(&mut h,"Harvest the crop before digging the soil.");return}
        input.break_=false;
        dirty.0.extend(world.set_block(pos,Block::Dirt)); // restore until mined normally
        return
    }
    if input.break_&&target==Block::CampMat&&world.camp==Some(pos){
        // Clear only after normal break can succeed (single-pulse block).
        if !h.survival||h.count(Block::CampMat)<999 {world.camp=None;spawn.0=world.find_spawn();}
    }
    if !input.action{return}
    if target==Block::CampMat{
        input.action=false;
        if pos.y<world.height_limit()-2&&world.get(pos+IVec3::Y)==Block::Air&&world.get(pos+IVec3::Y*2)==Block::Air{
            world.camp=Some(pos);spawn.0=pos.as_vec3()+Vec3::new(0.5,1.0,0.5);
            notify(&mut h,"Camp saved as respawn point.");
        }else{notify(&mut h,"Camp needs two clear blocks above it.");}
        return
    }
    if matches!(selected,Block::ReedVest|Block::IronVest){input.action=false;equip(&mut h);return}
    if selected==Block::Hoe{
        input.action=false;
        if h.has_selected(Block::Hoe)&&matches!(target,Block::Grass|Block::Dirt)&&world.get(pos+IVec3::Y)==Block::Air{
            dirty.0.extend(world.set_block(pos,Block::TilledEarth));h.wear(Block::Hoe);notify(&mut h,"Tilled earth. Plant sungrain with USE.");
        }else{notify(&mut h,"Aim the cultivator at exposed grass or dirt.")}
    }else if selected==Block::SeedPouch{
        input.action=false;
        let plant=pos+IVec3::Y;
        if target==Block::TilledEarth&&world.get(plant)==Block::Air&&plant.y<world.height_limit()&&h.consume(Block::SeedPouch){
            dirty.0.extend(world.set_block(plant,Block::CropShoot));notify(&mut h,"Seed planted. Needs sunlight and nearby water.");
        }else{notify(&mut h,"Plant seeds on clear tilled earth.")}
    }
}
fn equip(h:&mut Hotbar){
    let b=h.block();
    if !h.has_selected(b){notify(h,"Craft a vest before equipping it.");return}
    if h.equipped==Some(b){h.equipped=None;notify(h,"Vest removed.")}
    else{h.equipped=Some(b);notify(h,format!("Equipped {}",b.name()));}
}

#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn crate_transfer_is_conservative_and_bounded(){
        let mut h=Hotbar{survival:true,..Default::default()};
        h.add(Block::Stone,110);
        let mut slots=vec![];
        for _ in 0..11{deposit(&mut h,&mut slots,Block::Stone);}
        assert_eq!(h.count(Block::Stone),11);assert_eq!(slots,vec![(Block::Stone as u8,99)]);
        for _ in 0..11{withdraw(&mut h,&mut slots,Block::Stone);}
        assert!(slots.is_empty());assert_eq!(h.count(Block::Stone),110);
        h.inventory[Block::Stone as usize]=999;slots.push((Block::Stone as u8,10));
        assert_eq!(withdraw(&mut h,&mut slots,Block::Stone),0);assert_eq!(slots[0].1,10);
    }
    #[test]fn crop_needs_soil_light_water_and_harvest_is_atomic(){
        let mut w=VoxelWorld::new(20260,4);let p=IVec3::new(1,61,1);w.ensure_chunk(chunk_of(p));
        w.set_block(p-IVec3::Y,Block::TilledEarth);w.set_block(p,Block::CropShoot);
        assert_eq!(advance_crop(&w,p),None);
        w.set_block(p+IVec3::X,Block::Water);assert_eq!(advance_crop(&w,p),Some(Block::CropYoung));
        w.set_block(p+IVec3::Y,Block::Stone);assert_eq!(advance_crop(&w,p),None);
        w.set_block(p+IVec3::Y,Block::Air);w.set_block(p,Block::CropYoung);
        assert_eq!(advance_crop(&w,p),Some(Block::CropRipe));
        let mut h=Hotbar{survival:true,..Default::default()};h.add(Block::Grain,998);
        assert!(!harvest(&mut h,Block::CropRipe));assert_eq!(h.count(Block::SeedPouch),0);
        h.inventory[Block::Grain as usize]=0;assert!(harvest(&mut h,Block::CropRipe));
        assert_eq!(h.count(Block::Grain),3);assert_eq!(h.count(Block::SeedPouch),2);
    }
}
