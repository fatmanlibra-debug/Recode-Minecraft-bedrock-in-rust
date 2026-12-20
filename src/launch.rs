//! Launcher configuration shared with Android's native launcher.
use std::{fs, path::PathBuf};
use bevy::prelude::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Recipe { pub input: u8, pub cost: u16, pub output: u8, pub amount: u16 }

#[derive(Resource, Debug)]
pub struct LaunchConfig {
    pub slot: u8, pub seed: u32, pub survival: bool, pub graphics: u8, pub recipes: Vec<Recipe>,
}
impl Default for LaunchConfig {
    fn default() -> Self { Self { slot: 0, seed: 20260, survival: false, graphics: 0, recipes: Vec::new() } }
}
pub fn data_dir() -> PathBuf {
    #[cfg(target_os = "android")]
    { PathBuf::from("/data/data/com.voxelwild.game/files") }
    #[cfg(not(target_os = "android"))]
    { directories::ProjectDirs::from("com", "RustVoxel", "Sandbox")
        .map(|p| p.data_local_dir().to_path_buf()).unwrap_or_else(|| PathBuf::from(".")) }
}
fn valid_block(id: u8) -> bool { (1..=20).contains(&id) && id != 10 && id != 11 }
impl LaunchConfig {
    pub fn parse(text: &str) -> Self {
        let mut config = Self::default();
        for line in text.lines().take(132) {
            let Some((key, value)) = line.split_once('=') else { continue; };
            match key {
                "slot" => if let Ok(v) = value.parse::<u8>() { if v < 6 { config.slot = v; } },
                "seed" => if let Ok(v) = value.parse() { config.seed = v; },
                "survival" => config.survival = value == "1",
                "graphics" => if let Ok(v) = value.parse::<u8>() { if v < 3 { config.graphics = v; } },
                "recipe" => {
                    let Ok(v) = value.split(',').map(str::parse::<u16>).collect::<Result<Vec<_>,_>>() else {continue;};
                    if v.len() == 4 && v[0] <= 20 && v[2] <= 20 && valid_block(v[0] as u8)
                        && valid_block(v[2] as u8) && v[0] != v[2] && (1..=64).contains(&v[1])
                        && (1..=64).contains(&v[3]) && config.recipes.len() < 128 {
                        config.recipes.push(Recipe { input: v[0] as u8, cost:v[1], output:v[2] as u8, amount:v[3] });
                    }
                }
                _ => {}
            }
        }
        config
    }
    pub fn read() -> Self {
        let path = data_dir().join("launch.txt");
        if fs::metadata(&path).map(|m| m.len() <= 32768).unwrap_or(false) {
            if let Ok(text) = fs::read_to_string(path) { return Self::parse(&text); }
        }
        Self::default()
    }
    pub fn world_path(&self) -> PathBuf {
        data_dir().join(if self.slot == 0 { "world.ron".into() } else { format!("world_{}.ron", self.slot) })
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn parses_profile_and_recipe_with_bounds() {
        let c=LaunchConfig::parse("slot=3\nseed=4294967295\nsurvival=1\ngraphics=2\nrecipe=6,1,8,4\nrecipe=255,1,8,4\nrecipe=1,0,2,1");
        assert_eq!(c.slot,3); assert_eq!(c.seed,u32::MAX); assert!(c.survival);
        assert_eq!(c.recipes,vec![Recipe{input:6,cost:1,output:8,amount:4}]);
    }
    #[test] fn rejects_invalid_slots_and_modes() {
        let c=LaunchConfig::parse("slot=9\nseed=-1\nsurvival=bad\ngraphics=9\nrecipe=1,1,11,1");
        assert_eq!(c.slot,0); assert_eq!(c.seed,20260); assert!(!c.survival); assert_eq!(c.graphics,0); assert!(c.recipes.is_empty());
    }
}