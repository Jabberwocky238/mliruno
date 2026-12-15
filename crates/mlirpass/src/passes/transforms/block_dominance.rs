//! 跨嵌套 region 的块支配关系（MLIR `DominanceInfo` 的块版本）：不同 region 的块先提到同一 region 里的祖先块再比；
//! 同一 region 里按该 region 的支配树（[`Dominators`]）。

use alloc::vec::Vec;
use core::cell::RefCell;

use mlircontext::{BlockId, IdMap, RegionId};
use mlirformat::SsaCfg;

use super::dominance::Dominators;

/// 一个 region 的支配树：块、块 → 序号、支配树
struct Tree {
    blocks: Vec<BlockId>,
    index: IdMap<BlockId, usize>,
    dom: Dominators,
}

impl Tree {
    fn idx(&self, b: BlockId) -> Option<usize> {
        self.index.get(&b).copied()
    }
}

/// 块支配关系的查询。各 region 的支配树第一次用到时建、之后复用（持有 `&SsaCfg`，存活期间 IR 不变）；原来每次查询都
/// 重建整棵树、块序号还按线性查找，一次 O(块²)（编译速度）
pub(super) struct BlockDominance<'r, 'a> {
    ssa: &'r SsaCfg<'a>,
    trees: RefCell<IdMap<RegionId, Tree>>,
}

impl<'r, 'a> BlockDominance<'r, 'a> {
    pub(super) fn new(ssa: &'r SsaCfg<'a>) -> Self {
        Self { ssa, trees: RefCell::new(IdMap::default()) }
    }
}

impl BlockDominance<'_, '_> {
    /// 块的后继
    fn succs(&self, b: BlockId) -> Vec<BlockId> {
        self.ssa.block(b).ops().last().map(|t| self.ssa.op(t).successors().to_vec()).unwrap_or_default()
    }

    /// 在 region 的支配树（块以序号表示）上算 `f`
    fn with_tree<R>(&self, r: RegionId, f: impl FnOnce(&Tree) -> R) -> R {
        if let Some(t) = self.trees.borrow().get(&r) {
            return f(t);
        }
        let blocks = self.ssa.region(r).blocks().to_vec();
        let mut index = IdMap::default();
        for (i, &b) in blocks.iter().enumerate() {
            index.entry(b).or_insert(i);
        }
        let succs: Vec<Vec<usize>> = blocks.iter().map(|&x| self.succs(x).into_iter().filter_map(|y| index.get(&y).copied()).collect()).collect();
        let dom = Dominators::new(&succs);
        let t = Tree { blocks, index, dom };
        let out = f(&t);
        self.trees.borrow_mut().insert(r, t);
        out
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
        self.with_tree(r, |t| {
            let (Some(ia), Some(mut x)) = (t.idx(a), t.idx(b)) else { return false };
            loop {
                if x == ia {
                    return true;
                }
                match t.dom.idom[x] {
                    Some(p) if p != x => x = p,
                    _ => return false,
                }
            }
        })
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
        self.with_tree(r, |t| {
            let i = t.idx(b)?;
            match t.dom.idom[i] {
                Some(p) if p != i => Some(t.blocks[p]),
                _ => None,
            }
        })
    }

    /// 从所在 region 的入口块可达
    pub(super) fn reachable(&self, b: BlockId) -> bool {
        let Some(r) = self.region(b) else { return false };
        self.with_tree(r, |t| t.idx(b).is_some_and(|i| t.dom.idom[i].is_some()))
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
        self.with_tree(r, |t| {
            let mut chain = Vec::new();
            let mut i = t.idx(a2)?;
            loop {
                chain.push(i);
                match t.dom.idom[i] {
                    Some(p) if p != i => i = p,
                    _ => break,
                }
            }
            let mut j = t.idx(b2)?;
            loop {
                if chain.contains(&j) {
                    return Some(t.blocks[j]);
                }
                match t.dom.idom[j] {
                    Some(p) if p != j => j = p,
                    _ => return None,
                }
            }
        })
    }
}
