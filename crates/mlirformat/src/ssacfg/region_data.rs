//! [`RegionData`]：存起来的 region
use mlircontext::{BlockId, Ids, OpId};

#[derive(Debug, Clone)]
pub(super) struct RegionData {
    pub(super) blocks: Ids<BlockId>,
    pub(super) parent: Option<OpId>,
}
