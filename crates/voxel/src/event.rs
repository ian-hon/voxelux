use item::stack::ItemStack;

pub enum VoxelEvent {
    Break,
    Place,
    // TODO: `who` is todo. needs to point to EntityId
    Interact { who: u8, item: Option<ItemStack> },
    CaughtFire,
    Exploded,
}
