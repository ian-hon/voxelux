use crate::item::ItemId;

// stack doesnt really mean a stack, it just means an instance of the item
pub struct ItemStack {
    item: ItemId,
    count: u16, // 65k items lol
    metadata: u8, // TODO
}
