//! [`At`]：op 放进块里的位置
use mlircontext::{BlockId, OpId};

/// Where an op goes into a block
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum At {
    Start(BlockId),
    End(BlockId),
    Before(OpId),
    After(OpId),
}
