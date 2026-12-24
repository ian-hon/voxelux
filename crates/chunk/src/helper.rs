use bevy_math::IVec3;

// walk order: X > Y > Z
// size: how many cells in each axis (assume cube, so all sides same)
//
// eg:
// SUBCHUNK_PER_AXIS for subchunks in a chunk
// SUBCHUNK_SIZE for voxels in a subchunk
pub fn pos_to_index(pos: IVec3, size: i32) -> usize {
    (pos.x + pos.y * size + pos.z * size * size) as usize
}

pub fn index_to_pos(index: usize, size: i32) -> IVec3 {
    let i = index as i32;
    
    IVec3::new(i % size, (i / size) % size, i / (size * size))
}
