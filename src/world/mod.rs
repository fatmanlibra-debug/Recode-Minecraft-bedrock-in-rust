mod terrain;

use bevy::prelude::*;
pub use terrain::WorldConfig;

pub struct ChunkPlugin;

impl Plugin for ChunkPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, terrain::spawn_initial_chunks);
    }
}
