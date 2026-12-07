//! [`Links`]：op 在块里的位置
use mlircontext::{BlockId, OpId};

/// Where an op is: its block and its neighbours there
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct Links {
    pub(super) parent: Option<BlockId>,
    pub(super) prev: Option<OpId>,
    pub(super) next: Option<OpId>,
}
