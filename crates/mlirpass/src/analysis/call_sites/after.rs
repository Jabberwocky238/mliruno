//! 函数里的某处是不是在一次调用之后 [`CallFacts`]

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::vec;
use alloc::vec::Vec;

use mlircontext::{BlockId, IdMap, IdSet, OpId};
use mlircontext::StaticSingleAssignment;

use super::CallSites;
use crate::behaviors::Roles;

/// 判“调用之后”用的整函数事实
pub(crate) struct CallFacts {
    pub(crate) sites: CallSites,
    /// 含调用的循环里的块
    pub(crate) hot: BTreeSet<BlockId>,
}

/// 一个定义的“调用之后”（[`CallFacts::after_call`] 逐块问）。两张集合只看定义所在的块：同一块里接连的定义（提到一处的几千个
/// 常量）共用，不各走一遍
#[derive(Default)]
pub(crate) struct AfterCall {
    home: Option<BlockId>,
    /// 出了 `home` 就已经过调用：定义之后本块还有调用，或 `home` 在含调用的循环里（绕一圈回来经过调用）
    always: bool,
    /// 往回走过、路上没有调用的块（答案为否）
    clean: IdSet<BlockId>,
    /// 往回走到了调用的路上的块（答案为是）
    crossed: IdSet<BlockId>,
}

impl CallFacts {
    /// `a` 换成定义 `d`（在块 `home` 里）的“调用之后”
    pub(crate) fn after(&self, a: &mut AfterCall, d: OpId, home: Option<BlockId>) {
        if a.home != home {
            *a = AfterCall { home, ..AfterCall::default() };
        }
        a.always = home.is_some_and(|h| self.sites.between(h, self.sites.at(d), u32::MAX) || self.hot.contains(&h));
    }

    /// 判“调用之后”用的整函数事实。重做（[`Self::remat`]、[`Self::remat_offsets`]）只插、只删不是调用也不是块尾的 op，
    /// 这几样在它们的循环里不变
    pub(crate) fn new(ssa: &StaticSingleAssignment<'_>, blocks: &[BlockId], roles: Roles<'_>) -> Self {
        let sites = CallSites::new(ssa, blocks, roles);
        let hot = if sites.is_empty() { BTreeSet::new() } else { Self::call_loops(ssa, blocks, roles) };
        Self { sites, hot }
    }

    /// 块 `b` 的入口是不是在定义的"调用之后"：从定义往后、先经过一个调用（它所在块里它之后的调用，或从那里能走到的含调用的块）
    /// 再走到 `b`。调用在定义之前、定义到用处之间没有调用时，用处不算调用之后（1a1a634a0 起常量重做按这个判；remat_offsets 同口径）。
    ///
    /// `b` 要由定义所在的块支配（用处所在的块、用处所在循环的唯一进入前驱都是）：这时从 `b` 往回、不越过定义所在的块能走到的块，
    /// 都从定义走得到，所以其中有调用就是；再往前绕的情形只剩回到定义所在的块，即 [`AfterCall::always`]。
    /// 走过的块两种答案都记下，同一个定义的下一个用处走到它们就停：很多用处共用一段长路、调用在路的开头时，只记“否”
    /// 会让每个用处都重走一遍。
    /// 只走定义到用处这一段、遇到调用就停：原来为每个定义（后来为每个有定义的块）求出整张集合，块多时是平方级的
    pub(crate) fn after_call(&self, ssa: &StaticSingleAssignment<'_>, a: &mut AfterCall, b: BlockId) -> bool {
        if a.always || Some(b) == a.home {
            return a.always && (Some(b) != a.home || self.hot.contains(&b));
        }
        let preds = |b: BlockId| ssa.block(b).preds().iter().filter_map(|p| ssa.op(p.op).parent_block()).collect::<Vec<_>>();
        if a.crossed.contains(&b) {
            return true;
        }
        // 走过的块 → 从它往 `b` 去的下一块
        let mut next: IdMap<BlockId, BlockId> = IdMap::default();
        let mut work: Vec<(BlockId, BlockId)> = preds(b).into_iter().map(|p| (p, b)).collect();
        while let Some((p, to)) = work.pop() {
            if Some(p) == a.home || a.clean.contains(&p) || next.contains_key(&p) {
                continue;
            }
            if self.sites.any_in(p) || a.crossed.contains(&p) {
                let mut q = to;
                while a.crossed.insert(q) && q != b {
                    q = next[&q];
                }
                return true;
            }
            next.insert(p, to);
            work.extend(preds(p).into_iter().map(|q| (q, p)));
        }
        a.clean.extend(next.into_keys());
        false
    }

    /// 含调用的循环里的块：与某个调用块互相可达，即含调用、有环的强连通分量（Tarjan，一遍走完；
    /// 原来从每个调用块各走两遍全图，调用多又不在环里的大函数是平方级的）
    fn call_loops(ssa: &StaticSingleAssignment<'_>, blocks: &[BlockId], roles: Roles<'_>) -> BTreeSet<BlockId> {
        let index: BTreeMap<BlockId, usize> = blocks.iter().enumerate().map(|(i, &b)| (b, i)).collect();
        let succs: Vec<Vec<usize>> = blocks
            .iter()
            .map(|&b| ssa.block(b).ops().last().map(|t| ssa.op(t).successors().iter().filter_map(|s| index.get(s).copied()).collect()).unwrap_or_default())
            .collect();
        const NEW: usize = usize::MAX;
        let n = blocks.len();
        let (mut order, mut low, mut open) = (vec![NEW; n], vec![NEW; n], vec![false; n]);
        let (mut stack, mut next, mut hot) = (Vec::new(), 0, BTreeSet::new());
        for root in 0..n {
            if order[root] != NEW {
                continue;
            }
            // （块，下一个要看的后继）；不递归，块多时不占调用栈
            let mut walk = vec![(root, 0)];
            while let Some(&mut (b, ref mut k)) = walk.last_mut() {
                if *k == 0 {
                    (order[b], low[b], open[b]) = (next, next, true);
                    next += 1;
                    stack.push(b);
                }
                if let Some(&t) = succs[b].get(*k) {
                    *k += 1;
                    if order[t] == NEW {
                        walk.push((t, 0));
                    } else if open[t] {
                        low[b] = low[b].min(order[t]);
                    }
                    continue;
                }
                walk.pop();
                if let Some(&(p, _)) = walk.last() {
                    low[p] = low[p].min(low[b]);
                }
                if low[b] == order[b] {
                    let at = stack.iter().rposition(|&x| x == b).unwrap_or(0);
                    let group = stack.split_off(at);
                    for &x in &group {
                        open[x] = false;
                    }
                    let cyclic = group.len() > 1 || succs[b].contains(&b);
                    if cyclic && group.iter().any(|&x| ssa.block(blocks[x]).ops().any(|o| roles.is_call(ssa, o))) {
                        hot.extend(group.iter().map(|&x| blocks[x]));
                    }
                }
            }
        }
        hot
    }
}
