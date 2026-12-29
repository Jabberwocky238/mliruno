//! 支配边界 [`Frontiers`]：放块参数（phi）的 pass 用。

use alloc::vec::Vec;

use mlircontext::{BlockId, IdMap, RegionId};
use mlircontext::StaticSingleAssignment;

use super::RegionDom;

/// 一个 region 的块、前驱、支配树的子节点与支配边界（同 LLVM PromoteMemToReg：每个 region 只算一次，
/// 一次运行里各槽共用；原来每提升一个槽都重算一遍、再扫一遍整个 region，代价是槽数 × 函数大小）
pub(crate) struct Frontiers {
    pub(crate) blocks: Vec<BlockId>,
    /// 块 → 在 `blocks` 里的序号
    pub(crate) index: IdMap<BlockId, usize>,
    /// 各块的前驱（块序号）
    pub(crate) preds: Vec<Vec<usize>>,
    /// 各块的直接支配者（入口指向自己，不可达的为 `None`）
    pub(crate) idom: Vec<Option<usize>>,
    /// 支配树的子节点
    pub(crate) children: Vec<Vec<usize>>,
    /// 支配边界
    pub(crate) df: Vec<Vec<usize>>,
}

impl Frontiers {
    pub(crate) fn new(ssa: &StaticSingleAssignment<'_>, region: RegionId) -> Self {
        let g = RegionDom::new(ssa, region);
        let dom = &g.tree;
        // 直接支配者按原来的约定：入口指向自己，不可达的为 None
        let idom: Vec<Option<usize>> = (0..g.blocks.len()).map(|i| dom.reachable(i).then(|| dom.idom(i).unwrap_or(i))).collect();
        let children: Vec<Vec<usize>> = (0..g.blocks.len()).map(|i| dom.children(i).to_vec()).collect();
        let df = dom.frontiers(&g.succs[..]);
        let preds = g.preds();
        let RegionDom { blocks, index, .. } = g;
        Self { blocks, index, preds, idom, children, df }
    }
}
