//! 栈对象活着的区间 [`slot_lifetimes`]：按 `lifetime.start` / `lifetime.end` 标记做前向数据流。栈着色用。

use alloc::collections::BTreeMap;
use alloc::vec;
use alloc::vec::Vec;

use mlircontext::{BlockId, IdMap, OpId};
use mlircontext::StaticSingleAssignment;

/// 活着的一段：（块，从第几个 op 起，到第几个 op 止（含））
pub(crate) type LiveSpan = (BlockId, usize, usize);

/// `k` 个对象各自活着的区间。`ops`：各块的 op；`mark`：标记 op → （第几个对象，是开始？）
pub(crate) fn slot_lifetimes(ssa: &StaticSingleAssignment<'_>, blocks: &[BlockId], ops: &[Vec<OpId>], mark: &IdMap<OpId, (usize, bool)>, k: usize) -> Vec<Vec<LiveSpan>> {
    let mut spans: Vec<Vec<LiveSpan>> = vec![Vec::new(); k];
    // 前向数据流：块出口活着的
    let block_ix: BTreeMap<BlockId, usize> = blocks.iter().enumerate().map(|(i, &b)| (b, i)).collect();
    let preds: Vec<Vec<usize>> = blocks
        .iter()
        .map(|&b| ssa.block(b).preds().iter().filter_map(|u| ssa.op(u.op).parent_block().and_then(|p| block_ix.get(&p).copied())).collect())
        .collect();
    let mut out: Vec<Vec<bool>> = vec![vec![false; k]; blocks.len()];
    let mut inn: Vec<Vec<bool>> = vec![vec![false; k]; blocks.len()];
    loop {
        let mut changed = false;
        for bi in 0..blocks.len() {
            let mut live = vec![false; k];
            for &p in &preds[bi] {
                for i in 0..k {
                    live[i] |= out[p][i];
                }
            }
            inn[bi].clone_from(&live);
            for o in &ops[bi] {
                if let Some(&(i, start)) = mark.get(o) {
                    live[i] = start;
                }
            }
            if live != out[bi] {
                out[bi] = live;
                changed = true;
            }
        }
        if !changed {
            break;
        }
    }
    // 各块里的活着区间
    for bi in 0..blocks.len() {
        let mut from: Vec<Option<usize>> = (0..k).map(|i| inn[bi][i].then_some(0)).collect();
        for (j, o) in ops[bi].iter().enumerate() {
            if let Some(&(i, start)) = mark.get(o) {
                if start {
                    if from[i].is_none() {
                        from[i] = Some(j);
                    }
                } else if let Some(s) = from[i].take() {
                    spans[i].push((blocks[bi], s, j));
                }
            }
        }
        let last = ops[bi].len().saturating_sub(1);
        for (i, s) in from.into_iter().enumerate() {
            if let Some(s) = s {
                spans[i].push((blocks[bi], s, last));
            }
        }
    }
    spans
}
