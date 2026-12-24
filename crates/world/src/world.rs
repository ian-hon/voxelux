// consider adding a registry so that theres multiple worlds

use std::collections::HashMap;

use bevy_math::IVec3;
use chunk::Chunk;

pub struct World {
    // whats the best way to structure the chunks?
    // is there some sort of spatial grid i can use?
    // or like just hashmap<pos, chunk>?
    // pub chunks: Vec<Chunk>,
    pub chunks: HashMap<IVec3, Chunk>,
    pub generator: Box<dyn Generator>
}

impl World {
    pub fn new() -> World {
        World {
            chunks: HashMap::new()
        }
    }
}
