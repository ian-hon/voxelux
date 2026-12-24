use chunk::chunk::CHUNK_VOLUME;
use voxel::Voxel;

pub trait Generator {
    fn generate() -> [Voxel; CHUNK_VOLUME];
}
