//! 跨嵌套 region 的块支配关系（MLIR `DominanceInfo` 的块版本）：不同 region 的块先提到同一 region 里的祖先块再比；
//! 同一 region 里按该 region 的支配树（[`Dominators`]）。

use alloc::vec::Vec;

use mlircontext::{BlockId, RegionId};
use mlirformat::SsaCfg;

use super::dominance::Dominators;

/// 块支配关系的查询
pub(super) struct BlockDominance<'r, 'a> {
    pub(super) ssa: &'r SsaCfg<'a>,
}

impl BlockDominance<'_, '_> {
    /// 块的后继
    fn succs(&self, b: BlockId) -> Vec<BlockId> {
        self.ssa.block(b).ops().last().map(|t| self.ssa.op(t).successors().to_vec()).unwrap_or_default()
    }

    /// region 的支配树（块以序号表示）
    fn tree(&self, r: RegionId) -> (Vec<BlockId>, Dominators) {
        let blocks = self.ssa.region(r).blocks().to_vec();
        let idx = |x: BlockId| blocks.iter().position(|&y| y == x);
        let succs: Vec<Vec<usize>> = blocks.iter().map(|&x| self.succs(x).into_iter().filter_map(idx).collect()).collect();
        let dom = Dominators::new(&succs);
        (blocks, dom)
    }

    /// 块所在的 region
    fn region(&self, b: BlockId) -> Option<RegionId> {
        self.ssa.block(b).parent()
    }

    /// `b` 或它的外层块中位于 region `r` 的那个
    fn lift(&self, mut b: BlockId, r: RegionId) -> Option<BlockId> {
        loop {
            if self.region(b) == Some(r) {
                return Some(b);
            }
            b = self.ssa.op(self.ssa.block(b).parent_op()?).parent_block()?;
        }
    }

    /// 同一 region 里 `a` 支配 `b`
    fn dominates_in_region(&self, a: BlockId, b: BlockId) -> bool {
        if a == b {
            return true;
        }
        let Some(r) = self.region(a) else { return false };
        let (blocks, dom) = self.tree(r);
        let idx = |x: BlockId| blocks.iter().position(|&y| y == x);
        let (Some(ia), Some(mut x)) = (idx(a), idx(b)) else { return false };
        loop {
            if x == ia {
                return true;
            }
            match dom.idom[x] {
                Some(p) if p != x => x = p,
                _ => return false,
            }
        }
    }

    /// `a` 支配 `b`：`b` 提到 `a` 的 region 后被 `a` 支配（`b` 在 `a` 里的 op 之内也算）
    pub(super) fn dominates(&self, a: BlockId, b: BlockId) -> bool {
        let Some(r) = self.region(a) else { return false };
        self.lift(b, r).is_some_and(|b2| self.dominates_in_region(a, b2))
    }

    /// `a` 严格支配 `b`（`a != b`；`b` 嵌在 `a` 的 op 里也算）
    pub(super) fn properly_dominates(&self, a: BlockId, b: BlockId) -> bool {
        a != b && self.dominates(a, b)
    }

    /// op `a` 严格支配 op `b`：`b` 提到 `a` 的块所在 region 后，同块时在 `a` 之后，或 `a` 包住 `b`，不同块时块支配
    /// （MLIR `DominanceInfo::properlyDominates(Operation*, Operation*)`，`enclosingOpOk`）
    pub(super) fn op_properly_dominates(&self, a: mlircontext::OpId, b: mlircontext::OpId) -> bool {
        if a == b {
            return false;
        }
        let Some(ba) = self.ssa.op(a).parent_block() else { return false };
        let Some(r) = self.region(ba) else { return false };
        let Some(b2) = core::iter::once(b).chain(self.ssa.op(b).ancestors()).find(|&o| self.ssa.op(o).parent_block().and_then(|x| self.region(x)) == Some(r)) else {
            return false;
        };
        if b2 == a {
            return true;
        }
        let Some(bb) = self.ssa.op(b2).parent_block() else { return false };
        if ba == bb { self.ssa.op(a).is_before(b2) } else { self.dominates_in_region(ba, bb) }
    }

    /// op `a` 支配 op `b`（含相同）
    pub(super) fn op_dominates(&self, a: mlircontext::OpId, b: mlircontext::OpId) -> bool {
        a == b || self.op_properly_dominates(a, b)
    }

    /// 同 region 里不是入口块时的直接支配者
    pub(super) fn idom(&self, b: BlockId) -> Option<BlockId> {
        let r = self.region(b)?;
        let (blocks, dom) = self.tree(r);
        let i = blocks.iter().position(|&y| y == b)?;
        match dom.idom[i] {
            Some(p) if p != i => Some(blocks[p]),
            _ => None,
        }
    }

    /// 从所在 region 的入口块可达
    pub(super) fn reachable(&self, b: BlockId) -> bool {
        let Some(r) = self.region(b) else { return false };
        let (blocks, dom) = self.tree(r);
        blocks.iter().position(|&y| y == b).is_some_and(|i| dom.idom[i].is_some())
    }

    /// 一组块的最近公共支配者（上游 `findNearestCommonDominator`：先提到同一 region）
    pub(super) fn nearest_common(&self, blocks: &[BlockId]) -> Option<BlockId> {
        let mut acc = *blocks.first()?;
        for &b in &blocks[1..] {
            acc = self.common_two(acc, b)?;
        }
        Some(acc)
    }

    fn common_two(&self, a: BlockId, b: BlockId) -> Option<BlockId> {
        // 把两边提到同一 region：取 `a` 的祖先 region 链里第一个也包住 `b` 的
        let mut x = a;
        let (a2, b2) = loop {
            let r = self.region(x)?;
            if let Some(y) = self.lift(b, r) {
                break (x, y);
            }
            x = self.ssa.op(self.ssa.block(x).parent_op()?).parent_block()?;
        };
        if a2 == b2 {
            return Some(a2);
        }
        let r = self.region(a2)?;
        let (blocks, dom) = self.tree(r);
        let idx = |x: BlockId| blocks.iter().position(|&y| y == x);
        let mut chain = Vec::new();
        let mut i = idx(a2)?;
        loop {
            chain.push(i);
            match dom.idom[i] {
                Some(p) if p != i => i = p,
                _ => break,
            }
        }
        let mut j = idx(b2)?;
        loop {
            if chain.contains(&j) {
                return Some(blocks[j]);
            }
            match dom.idom[j] {
                Some(p) if p != j => j = p,
                _ => return None,
            }
        }
    }
}
