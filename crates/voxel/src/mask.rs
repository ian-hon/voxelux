// masking for block states here
// we have 16 bits to use
// 16 isnt a hard limit, since we store it on MaterialDef
// so it can be anything we want

// templates
pub const EMPTY: u16 = 0;

pub const LIQUID_TYPE: u16 = 1 << 0;
