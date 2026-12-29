//! 块的遍历次序：控制流后序 [`post_order`]、逆后序 [`rpo_order`]。

use alloc::collections::BTreeSet;
use alloc::vec;
use alloc::vec::Vec;

use mlircontext::{BlockId, IdSet};
use mlircontext::StaticSingleAssignment;
use smallvec::{smallvec, SmallVec};

/// 从 `entry` 出发的 CFG 后序（后继按顺序先走第一个；同 `llvm::post_order`）。多数 region 只有一个块，不分配
pub(crate) fn post_order(ssa: &StaticSingleAssignment<'_>, entry: BlockId) -> SmallVec<[BlockId; 2]> {
    // 各块的后继取一次、放在栈里（原来每看一个后继都重取块与末尾 op 的节点）
    let succs = |b: BlockId| -> &[BlockId] { ssa.block(b).last_op().map_or(&[], |t| ssa.op(t).successors()) };
    let first = succs(entry);
    if first.is_empty() {
        return smallvec![entry];
    }
    let mut seen = IdSet::from_iter([entry]);
    let mut out = SmallVec::new();
    let mut stack = vec![(entry, 0usize, first)];
    while let Some(&mut (b, ref mut i, ss)) = stack.last_mut() {
        if let Some(&s) = ss.get(*i) {
            *i += 1;
            if seen.insert(s) {
                stack.push((s, 0, succs(s)));
            }
        } else {
            out.push(b);
            stack.pop();
        }
    }
    out
}

/// 块按逆后序编号（入口块第一个）：Fastalloc 按编号倒着处理块，在定义处才写溢出槽，要求用到值的块编号在定义它的块之后
/// （布局次序做不到：后端常把循环体放在条件块之前）。入口到不了的块放在最后（分配前已删掉）
pub(crate) fn rpo_order(ssa: &StaticSingleAssignment<'_>, blocks: &[BlockId]) -> Vec<BlockId> {
    let succs = |b: BlockId| -> Vec<BlockId> { ssa.block(b).ops().last().map(|t| ssa.op(t).successors().to_vec()).unwrap_or_default() };
    let Some(&entry) = blocks.first() else { return Vec::new() };
    let mut seen: BTreeSet<BlockId> = BTreeSet::new();
    let mut post = Vec::with_capacity(blocks.len());
    // （块，它的后继，下一个要看的后继）
    let mut stack = vec![(entry, succs(entry), 0usize)];
    seen.insert(entry);
    while let Some((b, ss, k)) = stack.last_mut() {
        if let Some(&s) = ss.get(*k) {
            *k += 1;
            if seen.insert(s) {
                let next = succs(s);
                stack.push((s, next, 0));
            }
        } else {
            post.push(*b);
            stack.pop();
        }
    }
    post.reverse();
    post.extend(blocks.iter().filter(|b| !seen.contains(b)));
    post
}
