//! [`Mapping`]：克隆时旧值 / 块 / op 到新的对应
use alloc::collections::BTreeMap;

use mlircontext::{BlockId, OpId, ValueId};

/// What a clone made of each value, block and op: [`SsaCfg::clone_op`] maps the values it is given
/// here, and adds what it makes
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Mapping {
    pub(super) values: BTreeMap<ValueId, ValueId>,
    pub(super) blocks: BTreeMap<BlockId, BlockId>,
    pub(super) ops: BTreeMap<OpId, OpId>,
}

impl Mapping {
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }

    #[inline]
    pub fn map_value(&mut self, from: ValueId, to: ValueId) {
        self.values.insert(from, to);
    }

    #[inline]
    pub fn map_block(&mut self, from: BlockId, to: BlockId) {
        self.blocks.insert(from, to);
    }

    /// What `v` maps to, `v` itself where nothing
    #[inline]
    pub fn value(&self, v: ValueId) -> ValueId {
        self.values.get(&v).copied().unwrap_or(v)
    }

    #[inline]
    pub fn block(&self, b: BlockId) -> BlockId {
        self.blocks.get(&b).copied().unwrap_or(b)
    }

    #[inline]
    pub fn op(&self, o: OpId) -> Option<OpId> {
        self.ops.get(&o).copied()
    }
}
