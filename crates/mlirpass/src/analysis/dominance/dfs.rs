//! 子节点按 LLVM 编号排列的支配树 [`DfsDom`]：产物次序要与上游一致的 pass（`lift-cf-to-scf`）用。

use alloc::vec;
use alloc::vec::Vec;
use std::collections::HashMap;

use mlircontext::BlockId;
use mlircontext::StaticSingleAssignment;
use moremath::DomTree;

/// 支配树（LLVM 的编号：先序 DFS，后继逆序入栈；子节点按编号）
pub(crate) struct DfsDom {
    blocks: Vec<BlockId>,
    /// 块 → 在 `blocks` 里的下标（建树时的快照）
    at: HashMap<BlockId, usize>,
    idom: Vec<Option<usize>>,
    children: Vec<Vec<usize>>,
}

impl DfsDom {
    /// `entry` 所在 region 的支配树
    pub(crate) fn new(ssa: &StaticSingleAssignment<'_>, entry: BlockId) -> Self {
        let r = ssa.block(entry).parent().expect("块在 region 里");
        let blocks = ssa.region(r).blocks().to_vec();
        let pos: HashMap<BlockId, usize> = blocks.iter().enumerate().map(|(i, &b)| (b, i)).collect();
        let at = |b: BlockId| pos.get(&b).copied();
        let succs: Vec<Vec<usize>> = blocks.iter().map(|&b| ssa.block(b).last_op().map(|t| ssa.op(t).successors()).unwrap_or_default().iter().copied().filter_map(at).collect()).collect();
        let n = blocks.len();
        let mut num = vec![usize::MAX; n];
        let mut order = Vec::new();
        let mut stack = vec![0usize];
        while let Some(v) = stack.pop() {
            if num[v] != usize::MAX {
                continue;
            }
            num[v] = order.len();
            order.push(v);
            stack.extend(succs[v].iter().rev().filter(|&&s| num[s] == usize::MAX));
        }
        let d = DomTree::new(&succs[..], 0);
        // 直接支配者按原来的约定：入口指向自己，不可达的为 None
        let idom: Vec<Option<usize>> = (0..n).map(|v| d.reachable(v).then(|| d.idom(v).unwrap_or(v))).collect();
        let mut children = vec![Vec::new(); n];
        for &v in order.iter().skip(1) {
            if let Some(p) = idom[v] {
                children[p].push(v);
            }
        }
        Self { blocks, at: pos, idom, children }
    }

    fn index(&self, b: BlockId) -> Option<usize> {
        self.at.get(&b).copied()
    }

    /// `a` 支配 `b`（`b` 不可达时算被支配，同 LLVM）
    pub(crate) fn dominates(&self, a: BlockId, b: BlockId) -> bool {
        if a == b {
            return true;
        }
        let Some(bi) = self.index(b).filter(|&i| self.idom[i].is_some()) else { return true };
        let Some(ai) = self.index(a).filter(|&i| self.idom[i].is_some()) else { return false };
        let mut cur = bi;
        while let Some(p) = self.idom[cur].filter(|&p| p != cur) {
            if p == ai {
                return true;
            }
            cur = p;
        }
        false
    }

    /// `b` 支配的块，支配树先序
    pub(crate) fn subtree(&self, b: BlockId) -> Vec<BlockId> {
        let Some(i) = self.index(b).filter(|&i| self.idom[i].is_some()) else { return Vec::new() };
        let mut out = Vec::new();
        let mut stack = vec![i];
        while let Some(v) = stack.pop() {
            out.push(self.blocks[v]);
            stack.extend(self.children[v].iter().rev());
        }
        out
    }
}
