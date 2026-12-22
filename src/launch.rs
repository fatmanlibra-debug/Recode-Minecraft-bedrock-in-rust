//! Validated launcher settings. Packs provide bounded data, never scripts or binaries.
use std::{collections::HashMap,fs,path::PathBuf};
use bevy::prelude::*;
use crate::blocks::{BLOCK_COUNT,TILE_COUNT,TILE_PX};

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct Recipe {
    pub input:u8,pub cost:u16,pub output:u8,pub amount:u16,pub extra:Option<(u8,u16)>,
}
impl Recipe {
    pub const fn single(input:u8,cost:u16,output:u8,amount:u16)->Self {Self{input,cost,output,amount,extra:None}}
    pub const fn double(input:u8,cost:u16,extra:u8,extra_cost:u16,output:u8,amount:u16)->Self {Self{input,cost,output,amount,extra:Some((extra,extra_cost))}}
}
#[derive(Resource,Debug)]
pub struct LaunchConfig {
    pub slot:u8,pub seed:u32,pub survival:bool,pub graphics:u8,pub generator:u8,pub palette:u8,pub expedition:bool,pub deep_dive:bool,
    pub recipes:Vec<Recipe>,pub textures:HashMap<usize,Vec<u8>>,
}
impl Default for LaunchConfig {
    fn default()->Self {Self{slot:0,seed:20260,survival:true,graphics:0,generator:7,palette:0,expedition:false,deep_dive:false,recipes:Vec::new(),textures:HashMap::new()}}
}
pub fn data_dir()->PathBuf {
    #[cfg(target_os="android")]
    {
        // Build and packaging select the same whitelisted package; the default is QA only.
        let package=option_env!("VOXELWILD_ANDROID_PACKAGE").unwrap_or("com.voxelwild.trailcraft019");
        PathBuf::from("/data/data").join(package).join("files")
    }
    #[cfg(not(target_os="android"))]
    {directories::ProjectDirs::from("com","RustVoxel","SandboxDepthsPreview").map(|p|p.data_local_dir().to_path_buf()).unwrap_or_else(||PathBuf::from("."))}
}
fn valid_block(id:u16)->bool {id>0 && (id as usize)<BLOCK_COUNT && id!=10 && id!=11 && id!=68 && id!=71 && !(103..=106).contains(&id) && !(116..=123).contains(&id)}
fn decode_rgb(hex:&str)->Option<Vec<u8>> {
    if hex.len()!=TILE_PX*TILE_PX*6 || !hex.is_ascii(){return None;}
    (0..hex.len()).step_by(2).map(|i|u8::from_str_radix(&hex[i..i+2],16).ok()).collect()
}
impl LaunchConfig {
    pub fn parse(text:&str)->Self {
        let mut c=Self::default();
        for line in text.lines().take(300) {
            let Some((key,value))=line.split_once('=') else {continue;};
            match key {
                "slot"=>if let Ok(v)=value.parse::<u8>() {if v<6 {c.slot=v;}},
                "seed"=>if let Ok(v)=value.parse(){c.seed=v;},
                "survival"=>c.survival=value=="1",
                "graphics"=>if let Ok(v)=value.parse::<u8>(){if v<3 {c.graphics=v;}},
                "generator"=>if let Ok(v)=value.parse::<u8>(){if v<=7 {c.generator=v;}},
                "expedition"=>c.expedition=value=="1",
                "deep_dive"=>c.deep_dive=value=="1",
                "palette"=>if let Ok(v)=value.parse::<u8>(){if v<=4 {c.palette=v;}},
                "recipe"=>{
                    let Ok(v)=value.split(',').map(str::parse::<u16>).collect::<Result<Vec<_>,_>>() else {continue;};
                    if (v.len()==4 || v.len()==6) && valid_block(v[0]) && valid_block(v[2]) && v[0]!=v[2]
                        && (1..=64).contains(&v[1]) && (1..=64).contains(&v[3]) && c.recipes.len()<128 {
                        let mut r=Recipe::single(v[0] as u8,v[1],v[2] as u8,v[3]);
                        if v.len()==6 {
                            if !valid_block(v[4]) || v[4]==v[0] || v[4]==v[2] || !(1..=64).contains(&v[5]) {continue;}
                            r.extra=Some((v[4] as u8,v[5]));
                        }
                        if !c.recipes.contains(&r){c.recipes.push(r);}
                    }
                }
                "texture"=>if let Some((tile,rgb))=value.split_once(',') {
                    if let Ok(id)=tile.parse::<usize>() {if id<TILE_COUNT {if let Some(bytes)=decode_rgb(rgb){c.textures.insert(id,bytes);}}}
                },
                _=>{}
            }
        }
        c
    }
    pub fn read()->Self {
        let path=data_dir().join("launch.txt");
        if fs::metadata(&path).map(|m|m.len()<=262144).unwrap_or(false) {if let Ok(text)=fs::read_to_string(path){return Self::parse(&text);}}
        Self::default()
    }
    pub fn world_path(&self)->PathBuf {data_dir().join(if self.slot==0 {"world.ron".into()} else {format!("world_{}.ron",self.slot)})}
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test] fn profile_two_ingredient_and_limits(){
        let c=LaunchConfig::parse("slot=3\nseed=4294967295\nsurvival=1\ngraphics=2\ngenerator=0\nrecipe=6,1,8,4\nrecipe=3,2,37,1,13,1\nrecipe=255,1,8,4\nrecipe=1,0,2,1");
        assert_eq!(c.slot,3);assert_eq!(c.seed,u32::MAX);assert!(c.survival);assert_eq!(c.generator,0);
        assert_eq!(c.recipes,vec![Recipe::single(6,1,8,4),Recipe::double(3,2,13,1,37,1)]);
    }
    #[test] fn depths_profile_and_generated_only_items(){
        let c=LaunchConfig::parse("generator=3\nrecipe=46,1,68,1\nrecipe=70,1,71,1\nrecipe=46,3,66,1");
        assert_eq!(c.generator,3);
        assert_eq!(c.recipes,vec![Recipe::single(46,3,66,1)]);
    }
    #[test] fn texture_validation(){
        let valid="aabbcc".repeat(256);
        let c=LaunchConfig::parse(&format!("texture=0,{valid}\ntexture=999,{valid}\ntexture=1,xyz\ntexture=2,é"));
        assert_eq!(c.textures.len(),1);assert_eq!(&c.textures[&0][0..3],&[0xaa,0xbb,0xcc]);
    }
    #[test] fn rejects_invalid_slots(){let c=LaunchConfig::parse("slot=9\nseed=-1\nsurvival=bad\ngraphics=9\nrecipe=1,1,11,1");assert_eq!(c.slot,0);assert_eq!(c.seed,20260);assert!(!c.survival);assert_eq!(c.graphics,0);assert!(c.recipes.is_empty());}
}
