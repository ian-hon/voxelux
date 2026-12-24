use bevy_math::IVec3;
use voxel::{self, voxel::{DEFAULT_VOXEL_RAW, DEFAULT_VOXEL}};
use voxel::Voxel;
use crate::helper::{index_to_pos, pos_to_index};

pub const SUBCHUNK_SIZE: usize = 4; // how many voxels in one subchunk
const SUBCHUNK_PER_AXIS: usize = 8; // how many subchunks in each direction
// 8 = 8^3 subchunks in one chunk
pub const CHUNK_SIZE: usize = SUBCHUNK_SIZE * SUBCHUNK_PER_AXIS;

pub const SUBCHUNK_TOTAL: usize = SUBCHUNK_PER_AXIS * SUBCHUNK_PER_AXIS * SUBCHUNK_PER_AXIS;
pub const CHUNK_VOLUME: usize = CHUNK_SIZE * CHUNK_SIZE * CHUNK_SIZE;
pub const SUBCHUNK_VOLUME: usize = SUBCHUNK_SIZE * SUBCHUNK_SIZE * SUBCHUNK_SIZE;

// 32 tall
// one subchunk is 4
// 32 / 4 = 8 subchunk heights
// optimal?
//
// one voxel -> 32 bits (4 bytes)
// 4^3 * 4 bytes = 256 bytes for one subchunk
// 8^3 * 256 bytes = 131k bytes for one chunk?

pub struct ChunkId(u16);

impl Into<usize> for ChunkId {
    fn into(self) -> usize {
        self.0 as usize
    }
}

impl From<usize> for ChunkId {
    fn from(value: usize) -> Self {
        ChunkId(value as u16)
    }
}

// world is split into increasingly smaller sections
// world -> chunk -> subchunk -> voxel
pub struct Chunk {
    position: IVec3, // chunk position, not world position
    
    // indices stores which subchunk points to which slot
    // default subchunks (pure air) are u16::MAX
    // 
    // the highest number for the values inside indices is
    // SUBCHUNK_TOTAL - 1 so u16 is fine for it
    //
    // walking order is this: X > Y > Z
    indices: [u16; SUBCHUNK_TOTAL],

    // stores the actual non-empty voxels themselves
    voxels: Vec<Voxel>,
}

impl Chunk {
    pub fn defrag(&mut self) {
        // TODO: defrag or re-assign structures or other references
        
        // rebuilds the indices and voxels
        // 
        // sometimes allocated subchunks become pure air,
        // but theyre still allocated inside `voxels`, and
        // indices still point to their slot
        //
        // so we can defrag and rebuild to save more memory

        let mut new_indices = [u16::MAX; SUBCHUNK_TOTAL];
        let mut new_voxels = vec![];

        let mut current_slot = 0;
        for i in 0..SUBCHUNK_TOTAL {
            // is there some bitwise op thats faster than O(n)?
            // then if default is always 0, can we just get running sum?

            let slot = self.indices[i];
            if slot == u16::MAX {
                continue;
            }

            let mut matches_default = true;
            let starting = slot as usize * SUBCHUNK_VOLUME;
            'inner: for v in 0..SUBCHUNK_VOLUME {
                if self.voxels[starting + v].0 ^ DEFAULT_VOXEL_RAW != 0 {
                    matches_default = false;
                    break 'inner;
                }
            }

            if !matches_default {
                // TODO: optimise lol
                new_voxels.append(&mut (self.voxels).clone()[starting..(starting + SUBCHUNK_VOLUME)].to_vec());
                new_indices[i] = current_slot;
                current_slot += 1;
            }
        }

        self.voxels = new_voxels;
        self.indices = new_indices;
    }

    pub fn world_position(&self) -> IVec3 {
        self.position * (CHUNK_SIZE as i32)
    }

    pub fn get(&self, pos: IVec3) -> Voxel {
        let subchunk_pos = pos / (SUBCHUNK_SIZE as i32);
        let local_pos = pos % (SUBCHUNK_SIZE as i32);
        let subchunk_index = pos_to_index(subchunk_pos, SUBCHUNK_PER_AXIS as i32);

        let slot = self.indices[subchunk_index];
        if slot.eq(&u16::MAX) {
            return DEFAULT_VOXEL;
        }

        let local_index = pos_to_index(local_pos, SUBCHUNK_SIZE as i32);
        self.voxels[(slot as usize * SUBCHUNK_VOLUME) + local_index]
    }

    pub fn set(&mut self, pos: IVec3, v: Voxel) {
        let subchunk_pos = pos / (SUBCHUNK_SIZE as i32);
        let local_pos = pos % (SUBCHUNK_SIZE as i32);
        let subchunk_index = pos_to_index(subchunk_pos, SUBCHUNK_PER_AXIS as i32);

        let mut slot = self.indices[subchunk_index];
        if slot.eq(&u16::MAX) {
            // it doesnt have a voxels record yet, need to add it
            slot = (self.voxels.len() / SUBCHUNK_VOLUME) as u16;

            self.indices[subchunk_index] = slot;
            self.voxels.append(&mut vec![DEFAULT_VOXEL; SUBCHUNK_VOLUME]);
        }
        // already have, so just use that

        let local_index = pos_to_index(local_pos, SUBCHUNK_SIZE as i32);
        self.voxels[(slot as usize * SUBCHUNK_VOLUME) + local_index] = v;
    }

    pub fn walk_subchunks<T: Fn(usize, u16) -> ()>(&self, act: T) {
        for (i, j) in self.indices.iter().enumerate() {
            act(i, *j);
        }
    }
}
