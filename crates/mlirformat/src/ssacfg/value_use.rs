//! [`Use`]：值（或块）的一处使用
use mlircontext::OpId;

/// A use of a value (operand `index` of `op`), or of a block (successor `index` of `op`)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Use {
    pub op: OpId,
    pub index: u32,
}
