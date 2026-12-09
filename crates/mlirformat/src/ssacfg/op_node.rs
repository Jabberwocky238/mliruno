//! [`OpNode`]：存起来的 op 与它的位置
use mlircontext::Operation;

use super::links::Links;

#[derive(Debug, Clone)]
pub(super) struct OpNode<'a> {
    pub(super) op: Operation<'a>,
    pub(super) links: Links,
    /// 读入时 op 在源文本里的起点（字节偏移）；不是读入的为 [`NO_POS`]
    pub(super) pos: u32,
}

/// 没有源位置
pub(super) const NO_POS: u32 = u32::MAX;
