//! [`BlockData`]：存起来的块
use core::marker::PhantomData;

use mlircontext::{Ids, OpId, RegionId, ValueId};

use super::value_use::Use;

#[derive(Debug, Clone, Default)]
pub(super) struct BlockData<'a> {
    pub(super) args: Ids<ValueId>,
    pub(super) first: Option<OpId>,
    pub(super) last: Option<OpId>,
    pub(super) len: u32,
    pub(super) parent: Option<RegionId>,
    /// 在 `parent` 的块表里的下标（块表每次改动由 ssacfg 就地重写后缀；不在 region 里为 0）
    pub(super) pos: u32,
    pub(super) preds: Ids<Use>,
    pub(super) _a: PhantomData<&'a ()>,
}
