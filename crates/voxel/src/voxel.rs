use crate::material::MaterialId;

// completely empty, air voxel
pub const DEFAULT_VOXEL_RAW: u32 = 0;
pub static DEFAULT_VOXEL: Voxel = Voxel(0);

// total 32 bits size
#[derive(Clone, Copy)]
pub struct Voxel(pub u32);
// {
//     material_id: MaterialId,
//     // use this state however you want
//     state: u16,
// }
impl Voxel {
    pub fn material_id(&self) -> MaterialId {
        MaterialId((self.0 >> 16) as u16)
    }

    pub fn state(&self) -> u16 {
        self.0 as u16
    }
}

// impl BitXor for Voxel {
//     type Output = Self;
    
//     fn bitxor(self, rhs: Self) -> Self::Output {
//         // expensive no?
//         (u32::from(self) ^ u32::from(rhs)).into()
//     }
// }

impl From<&Voxel> for u32 {
    fn from(value: &Voxel) -> Self {
        value.0
    }
}

impl From<u32> for Voxel {
    fn from(value: u32) -> Self {
        Voxel(value)
    }
}

impl From<MaterialId> for Voxel {
    fn from(value: MaterialId) -> Self {
        // only returns voxel without state, only material_id
        Voxel((value.0 as u32) << 16)
    }
}
