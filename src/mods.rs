use bevy::prelude::*;
use rhai::{Dynamic, Engine, Scope};
use std::{fs, path::Path};

#[derive(Clone, Debug)]
pub struct BlockDefinition {
    pub name: String,
    pub hardness: f32,
}

#[derive(Resource, Default)]
pub struct ModRegistry {
    pub loaded_mods: Vec<String>,
    pub blocks: Vec<BlockDefinition>,
    pub messages: Vec<String>,
}

pub struct ModsPlugin;
impl Plugin for ModsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, load_mod_scripts);
    }
}

fn load_mod_scripts(mut registry: ResMut<ModRegistry>) {
    let directory = Path::new("mods");
    if let Err(error) = fs::create_dir_all(directory) {
        warn!("Could not create mods directory: {error}");
        return;
    }

    let mut engine = Engine::new();
    let blocks = std::sync::Arc::new(std::sync::Mutex::new(Vec::<BlockDefinition>::new()));
    let block_sink = blocks.clone();
    engine.register_fn("register_block", move |name: &str, hardness: f64| {
        if let Ok(mut list) = block_sink.lock() {
            list.push(BlockDefinition { name: name.to_string(), hardness: hardness.clamp(0.1, 1000.0) as f32 });
        }
    });
    engine.register_fn("log", |message: &str| println!("[MOD] {message}"));
    engine.register_fn("engine_version", || "0.1.0".to_string());

    let entries = match fs::read_dir(directory) {
        Ok(entries) => entries,
        Err(error) => { warn!("Could not read mods directory: {error}"); return; }
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().and_then(|s| s.to_str()) != Some("rhai") { continue; }
        let source = match fs::read_to_string(&path) {
            Ok(source) => source,
            Err(error) => { warn!("Could not read {}: {error}", path.display()); continue; }
        };
        let mut scope = Scope::new();
        scope.push("mod_api", Dynamic::from("rust-voxel-api-1"));
        match engine.eval_with_scope::<Dynamic>(&mut scope, &source) {
            Ok(_) => {
                let name = path.file_stem().and_then(|s| s.to_str()).unwrap_or("unnamed").to_string();
                registry.loaded_mods.push(name);
                info!("Loaded mod: {}", path.display());
            }
            Err(error) => warn!("Mod error in {}: {error}", path.display()),
        }
    }
    if let Ok(mut registered) = blocks.lock() {
        registry.blocks.append(&mut registered);
    };
}
