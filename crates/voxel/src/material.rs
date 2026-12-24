use crate::{behaviour::Behaviour};

pub struct MaterialDef {
    pub name: Box<str>, // technical name (diamond_block)
    pub display_name: Box<str>, // ingame name (Diamond Block)
    pub behavior: Option<Box<dyn Behaviour>>,
    pub flags: u16,
}

// why not usize?
// usize is 64bit, and we kinda dont need it
// u16 is 16bits, so like 1/4th the size
// parsing u16 -> usize is negligible too
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct MaterialId(pub u16);

impl From<MaterialId> for usize {
    fn from(id: MaterialId) -> usize {
        id.0 as usize
    }
}

impl From<usize> for MaterialId {
    fn from(value: usize) -> Self {
        MaterialId(value as u16)
    }
}
