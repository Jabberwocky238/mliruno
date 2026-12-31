//! 跨嵌套 region 的支配关系（MLIR `DominanceInfo`）：不同 region 的块、op 先提到同一 region 里的祖先再比，
//! 同一 region 里问它的支配树。

use mlircontext::{BlockId, OpId, RegionId, StaticSingleAssignment};

use crate::rewriter::Rewriter;

/// `b` 或它的外层块中位于 region `r` 的那个
fn lift(ssa: &StaticSingleAssignment<'_>, mut b: BlockId, r: RegionId) -> Option<BlockId> {
    while ssa.block(b).parent() != Some(r) {
        b = ssa.op(ssa.block(b).parent_op()?).parent_block()?;
    }
    Some(b)
}

impl<L> Rewriter<'_, '_, L> {
    /// `a` 支配 `b`：`b` 提到 `a` 的 region 后是 `a`（走不到的也算）或被 `a` 支配
    pub(crate) fn block_dominates(&mut self, a: BlockId, b: BlockId) -> bool {
        let Some(r) = self.ssa().block(a).parent() else { return false };
        let Some(b) = lift(self.ssa(), b, r) else { return false };
        a == b || self.dominators(r).dominates(a, b)
    }

    /// op `a` 严格支配 op `b`：`b` 提到 `a` 所在的 region 后，同块时在 `a` 之后，或 `a` 包住 `b`，不同块时块支配
    /// （MLIR `DominanceInfo::properlyDominates(Operation*, Operation*)`，`enclosingOpOk`）
    pub(crate) fn op_properly_dominates(&mut self, a: OpId, b: OpId) -> bool {
        let Some(r) = self.ssa().op(a).parent_block().and_then(|x| self.ssa().block(x).parent()) else { return false };
        self.dominators(r).op_properly_dominates(a, b)
    }

    /// 一组块的最近公共支配者（上游 `findNearestCommonDominator`：先提到同一 region）
    pub(crate) fn nearest_common_dominator(&mut self, blocks: &[BlockId]) -> Option<BlockId> {
        let (&first, rest) = blocks.split_first()?;
        rest.iter().try_fold(first, |a, &b| self.common_two(a, b))
    }

    fn common_two(&mut self, mut a: BlockId, b: BlockId) -> Option<BlockId> {
        // 把两边提到同一 region：取 `a` 的祖先 region 链里第一个也包住 `b` 的
        let (r, b) = loop {
            let r = self.ssa().block(a).parent()?;
            if let Some(b) = lift(self.ssa(), b, r) {
                break (r, b);
            }
            a = self.ssa().op(self.ssa().block(a).parent_op()?).parent_block()?;
        };
        if a == b { Some(a) } else { self.dominators(r).nearest_common(a, b) }
    }
}
