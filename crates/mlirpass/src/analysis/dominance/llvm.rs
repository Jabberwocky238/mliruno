//! 按 LLVM 约定问支配树：产物次序要与上游一致的 pass（`lift-cf-to-scf`）用。

use alloc::vec;
use alloc::vec::Vec;

use mlircontext::{BlockId, ControlFlowGraph, DominatorTree, IdMap};

/// `a` 支配 `b`；`b` 走不到时算被支配
pub(crate) fn llvm_dominates<S: AsRef<ControlFlowGraph>>(dt: &DominatorTree<S>, a: BlockId, b: BlockId) -> bool {
    a == b || !dt.reachable(b) || dt.dominates(a, b)
}

/// 各个 `roots` 支配的块，支配树先序，子节点按 LLVM 的编号（先序深度优先，后继逆序入栈）；走不到的没有
pub(crate) fn llvm_subtrees<S: AsRef<ControlFlowGraph>>(cfg: &ControlFlowGraph, dt: &DominatorTree<S>, roots: &[BlockId]) -> Vec<Vec<BlockId>> {
    let mut number: IdMap<BlockId, usize> = IdMap::default();
    let mut stack: Vec<BlockId> = cfg.region(dt.region()).blocks().first().copied().into_iter().collect();
    while let Some(b) = stack.pop() {
        if number.contains_key(&b) {
            continue;
        }
        number.insert(b, number.len());
        stack.extend(cfg.block(b).successors().iter().rev().filter(|s| !number.contains_key(s)));
    }
    let subtree = |root: BlockId| {
        let mut out = Vec::new();
        let mut stack = if dt.reachable(root) { vec![root] } else { Vec::new() };
        while let Some(b) = stack.pop() {
            out.push(b);
            let from = stack.len();
            stack.extend(dt.children(b));
            stack[from..].sort_unstable_by_key(|c| core::cmp::Reverse(number[c]));
        }
        out
    };
    roots.iter().map(|&r| subtree(r)).collect()
}
