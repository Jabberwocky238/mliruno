//! 一个 region 的块图与支配树 [`RegionDom`]：块按 region 里的次序编号（0 为入口），后继取各块末尾 op 的后继。
//! 要支配关系的 pass 都从这里取，不各自排后继表。

use alloc::vec::Vec;

use mlircontext::{BlockId, IdMap, OpId, RegionId};
use mlircontext::StaticSingleAssignment;

use moremath::DomTree;

/// 一个 region 的块图与支配树（建的时候的快照，IR 改了控制流就作废）
pub(crate) struct RegionDom {
    pub(crate) blocks: Vec<BlockId>,
    /// 各块的后继（序号，照终结符里的次序；重复边照留，不在本 region 的不算）
    pub(crate) succs: Vec<Vec<usize>>,
    /// 支配树（按序号）
    pub(crate) tree: DomTree,
    /// 块 → 序号
    pub(crate) index: IdMap<BlockId, usize>,
}

impl RegionDom {
    pub(crate) fn new(ssa: &StaticSingleAssignment<'_>, region: RegionId) -> Self {
        let blocks = ssa.region(region).blocks().to_vec();
        let index: IdMap<BlockId, usize> = blocks.iter().enumerate().map(|(i, &b)| (b, i)).collect();
        let succs: Vec<Vec<usize>> = blocks
            .iter()
            .map(|&b| ssa.block(b).last_op().map_or_else(Vec::new, |t| ssa.op(t).successors().iter().filter_map(|s| index.get(s).copied()).collect()))
            .collect();
        let tree = DomTree::new(&succs[..], 0);
        Self { blocks, succs, tree, index }
    }

    /// 块 `b` 的序号；不在这个 region 的为 `None`
    #[inline]
    pub(crate) fn index(&self, b: BlockId) -> Option<usize> {
        self.index.get(&b).copied()
    }

    /// op `a` 严格支配 op `b`（`b` 在嵌套 region 里时先提到本 region 的祖先 op）。支配树用建时的快照，块内次序看现在的 IR
    #[cfg_attr(not(feature = "dialect-aarch64"), allow(dead_code))]
    pub(crate) fn op_properly_dominates(&self, ssa: &StaticSingleAssignment<'_>, a: OpId, b: OpId) -> bool {
        if a == b {
            return false;
        }
        let Some(ia) = ssa.op(a).parent_block().and_then(|x| self.index(x)) else { return false };
        let Some(b2) = core::iter::once(b).chain(ssa.op(b).ancestors()).find(|&o| ssa.op(o).parent_block().is_some_and(|x| self.index.contains_key(&x))) else {
            return false;
        };
        if b2 == a {
            return true;
        }
        let Some(x) = ssa.op(b2).parent_block().and_then(|x| self.index(x)) else { return false };
        if x == ia {
            return ssa.op(a).is_before(b2);
        }
        self.tree.strictly_dominates(ia, x)
    }

    /// 块 `a` 支配块 `b`（序号，都走得到；含相同）
    #[inline]
    pub(crate) fn dominates(&self, a: usize, b: usize) -> bool {
        self.tree.dominates(a, b)
    }

    /// 各块的前驱（序号，递增；重复边照留）
    pub(crate) fn preds(&self) -> Vec<Vec<usize>> {
        let mut preds = alloc::vec![Vec::new(); self.blocks.len()];
        for (v, ss) in self.succs.iter().enumerate() {
            for &s in ss {
                preds[s].push(v);
            }
        }
        preds
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 菱形：入口支配全部，两个分支互不支配，汇合点由入口直接支配；入口与不可达的节点没有直接支配者
    #[test]
    fn dominators() {
        let succs = vec![vec![1, 2], vec![3], vec![3], vec![], vec![3]];
        let t = DomTree::new(&succs[..], 0);
        assert_eq!((0..5).map(|i| t.idom(i)).collect::<Vec<_>>(), vec![None, Some(0), Some(0), Some(0), None]);
        assert!(!t.reachable(4));
        // 循环：0 → 1 → 2 → 1，2 → 3
        let succs = vec![vec![1], vec![2], vec![1, 3], vec![]];
        let t = DomTree::new(&succs[..], 0);
        assert_eq!((0..4).map(|i| t.idom(i)).collect::<Vec<_>>(), vec![None, Some(0), Some(1), Some(2)]);
    }
}
