//! 机器层的静态块频率（同 LLVM 的 BranchProbabilityInfo + BlockFrequencyInfo 的简化）：各块相对它最内层循环头
//! （不在循环里的相对函数入口）每进一次的执行次数，0..=1。寄存器分配据此只在冷调用周围拆活跃区间，排块也可用。
//!
//! 边概率（同 LLVM BPI 的启发式，按优先次序）：
//! 1. 分支上的权重（`weights`：前端的 `likely` / `unlikely` / `cold_path` 经中端、选指令带下来的）；
//! 2. 去向"注定不返回"的块（终结符没有后继也不是返回，如 panic 之后的 `brk`；以及只通向这类块的块）几乎不走；
//! 3. 循环里的分支：留在循环里的一边对出循环的一边 31 : 1（同 LLVM 回边 124 : 4）；
//! 4. 其余等分。

use alloc::collections::BTreeSet;
use alloc::vec;
use alloc::vec::Vec;

use mlircontext::{BlockId, OpId};
use mlirformat::SsaCfg;

use super::dominance::Dominators;
use super::machine::Roles;

/// 去向不返回的块的权重（相对普通后继的 1 000）
const COLD_WEIGHT: u64 = 1;
/// 普通后继的权重
const NORMAL_WEIGHT: u64 = 1000;
/// 留在循环里的一边对出循环的一边
const STAY_WEIGHT: u64 = 31 * NORMAL_WEIGHT;

/// 函数各块的相对频率
pub(super) struct BlockFreq {
    rel: Vec<f64>,
}

impl BlockFreq {
    /// `blocks`：region 的块（下标即 `succs` / `dom` 里的编号）；`weights(t, i)`：终结符 `t` 第 `i` 个后继的权重（没有为 `None`）
    pub(super) fn new(ssa: &SsaCfg<'_>, roles: &Roles, blocks: &[BlockId], succs: &[Vec<usize>], dom: &Dominators, weights: impl Fn(OpId, usize) -> Option<u64>) -> Self {
        let n = blocks.len();
        let dominates = |a: usize, mut b: usize| -> bool {
            loop {
                if a == b {
                    return true;
                }
                match dom.idom[b] {
                    Some(p) if p != b => b = p,
                    _ => return false,
                }
            }
        };
        let mut preds: Vec<Vec<usize>> = vec![Vec::new(); n];
        for (b, ss) in succs.iter().enumerate() {
            for &s in ss {
                preds[s].push(b);
            }
        }
        // 注定不返回的块
        let mut doomed = vec![false; n];
        for (k, &b) in blocks.iter().enumerate() {
            if let Some(t) = ssa.block(b).ops().last() {
                doomed[k] = ssa.op(t).successors().is_empty() && !roles.is_ret(ssa, t);
            }
        }
        let mut changed = true;
        while changed {
            changed = false;
            for k in 0..n {
                if !doomed[k] && !succs[k].is_empty() && succs[k].iter().all(|&s| doomed[s]) {
                    doomed[k] = true;
                    changed = true;
                }
            }
        }
        // 自然循环：头 → 体
        let mut body_of: Vec<Option<BTreeSet<usize>>> = vec![None; n];
        for (b, ss) in succs.iter().enumerate() {
            for &h in ss {
                if dom.idom[b].is_none() || !dominates(h, b) {
                    continue;
                }
                let body = body_of[h].get_or_insert_with(|| BTreeSet::from([h]));
                let mut work = vec![b];
                while let Some(x) = work.pop() {
                    if body.insert(x) {
                        work.extend(preds[x].iter().copied());
                    }
                }
            }
        }
        // 各块最内层的循环头（体最小的那个）
        let mut header: Vec<Option<usize>> = vec![None; n];
        for (h, body) in body_of.iter().enumerate() {
            let Some(body) = body else { continue };
            for &x in body {
                let better = match header[x] {
                    Some(o) => body_of[o].as_ref().is_some_and(|ob| ob.len() > body.len()),
                    None => true,
                };
                if better {
                    header[x] = Some(h);
                }
            }
        }
        // 边概率
        let prob = |k: usize| -> Vec<f64> {
            let ss = &succs[k];
            let t = ssa.block(blocks[k]).ops().last();
            let inner = header[k].and_then(|h| body_of[h].as_ref());
            let w: Vec<u64> = ss
                .iter()
                .enumerate()
                .map(|(i, &s)| {
                    if let Some(x) = t.and_then(|t| weights(t, i)) {
                        return x;
                    }
                    if doomed[s] && !doomed[k] {
                        return COLD_WEIGHT;
                    }
                    match inner {
                        Some(body) if ss.iter().any(|x| !body.contains(x)) => {
                            if body.contains(&s) { STAY_WEIGHT } else { NORMAL_WEIGHT }
                        }
                        _ => NORMAL_WEIGHT,
                    }
                })
                .collect();
            let sum: u64 = w.iter().sum();
            w.iter().map(|&x| if sum == 0 { 0.0 } else { x as f64 / sum as f64 }).collect()
        };
        // 逆后序
        let mut order = Vec::with_capacity(n);
        let mut seen = vec![false; n];
        let mut stack: Vec<(usize, usize)> = vec![(0, 0)];
        if n > 0 {
            seen[0] = true;
        }
        while let Some(&mut (b, ref mut i)) = stack.last_mut() {
            if let Some(&s) = succs[b].get(*i) {
                *i += 1;
                if !seen[s] {
                    seen[s] = true;
                    stack.push((s, 0));
                }
            } else {
                order.push(b);
                stack.pop();
            }
        }
        order.reverse();
        // 相对频率：循环头为 1（不在循环里的入口为 1），沿逆后序、不经回边往前推
        let mut rel = vec![0.0f64; n];
        let probs: Vec<Vec<f64>> = (0..n).map(prob).collect();
        for &b in &order {
            let own = header[b];
            if own == Some(b) || (b == 0 && own.is_none()) {
                rel[b] = 1.0;
                continue;
            }
            let mut f = 0.0;
            for &p in &preds[b] {
                // 回边、以及从别的循环（内层）出来的边：内层循环的块各自相对内层的头，换算回本层按内层头的频率乘出口概率
                if dominates(b, p) {
                    continue;
                }
                let base = if header[p] == own { rel[p] } else { header[p].map_or(rel[p], |h| rel[h] * rel[p]) };
                for (i, &s) in succs[p].iter().enumerate() {
                    if s == b {
                        f += base * probs[p][i];
                    }
                }
            }
            rel[b] = f.min(1.0);
        }
        // 内层循环头的值是相对外层推出来的进入概率，内层的块相对内层头取 1
        Self { rel }
    }

    /// 块 `k` 相对它最内层循环头（不在循环里的相对入口）的频率，0..=1
    pub(super) fn relative(&self, k: usize) -> f64 {
        self.rel.get(k).copied().unwrap_or(0.0)
    }
}
