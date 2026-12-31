//! 自然循环（循环优化共用）：头、回边、循环体、入口边、出口。块都用 `BlockId` 表示，支配关系从 `rw.dominators(region)` 来。
//!
//! [`Loop`] 是建它那一刻的答案：要用的先查好，再改 IR；改了控制流之后重新取。

mod backedges;
mod induction;

pub(crate) use backedges::Backedges;
pub(crate) use induction::{offset_from, pointer_exit, ptr_offset};

use alloc::collections::BTreeSet;
use alloc::vec;
use alloc::vec::Vec;

use mlircontext::{BlockId, ControlFlowGraph, DominatorTree, IdMap, IdSet, OpId, RegionId, StaticSingleAssignment, ValueId};

use crate::Branches;

/// 自然循环
#[derive(PartialEq)]
pub(crate) struct Loop {
    pub(crate) header: BlockId,
    /// 回边的起点，按块在 region 里的次序
    pub(crate) latches: Vec<BlockId>,
    /// 循环里的块（含头），按块在 region 里的次序
    pub(crate) body: Vec<BlockId>,
    /// 从循环外进头的唯一前驱（只算走得到的）
    pub(crate) entering: Option<BlockId>,
    /// 出口：循环外、有循环里前驱的块，按块在 region 里的次序
    pub(crate) exits: Vec<BlockId>,
    /// 同 `body`，查有没有
    inside: IdSet<BlockId>,
}

impl Loop {
    pub(crate) fn contains(&self, b: BlockId) -> bool {
        self.inside.contains(&b)
    }
}

/// 一个 region 里走得到的块之间的前驱（按序号，升序不重复）；算循环时临时用
struct Preds<'r> {
    blocks: &'r [BlockId],
    of: Vec<Vec<usize>>,
}

impl<'r> Preds<'r> {
    fn new<S: AsRef<ControlFlowGraph>>(cfg: &'r ControlFlowGraph, dt: &DominatorTree<S>) -> Self {
        let blocks = cfg.region(dt.region()).blocks();
        let mut of = vec![Vec::new(); blocks.len()];
        for (i, &b) in blocks.iter().enumerate().filter(|x| dt.reachable(*x.1)) {
            for &s in cfg.block(b).successors() {
                let p: &mut Vec<usize> = &mut of[cfg.block(s).index()];
                if p.last() != Some(&i) {
                    p.push(i);
                }
            }
        }
        Self { blocks, of }
    }

    /// 头 `h` 与不经过它能走到 `from` 的块，升序。`mark` 按轮次 `round` 复用，不清零
    fn body(&self, h: usize, from: &[usize], mark: &mut [usize], round: usize) -> Vec<usize> {
        mark[h] = round;
        let mut body = vec![h];
        let mut stack = from.to_vec();
        while let Some(x) = stack.pop() {
            if mark[x] == round {
                continue;
            }
            mark[x] = round;
            body.push(x);
            stack.extend(self.of[x].iter().copied().filter(|&p| mark[p] != round));
        }
        body.sort_unstable();
        body
    }

    /// 各循环头与它的回边起点
    fn heads<S: AsRef<ControlFlowGraph>>(&self, dt: &DominatorTree<S>) -> Vec<(usize, Vec<usize>)> {
        let latches = |h: usize| self.of[h].iter().copied().filter(|&p| dt.dominates(self.blocks[h], self.blocks[p])).collect::<Vec<_>>();
        (0..self.blocks.len()).map(|h| (h, latches(h))).filter(|x| !x.1.is_empty()).collect()
    }
}

/// 全部自然循环，里层（块少）的在前。每个循环只走自己的块，总代价是各循环体大小之和（dev 档的大函数头多、块多，
/// 按头 × 块数会卡死）
pub(crate) fn loops<S: AsRef<ControlFlowGraph>>(cfg: &ControlFlowGraph, dt: &DominatorTree<S>) -> Vec<Loop> {
    let g = Preds::new(cfg, dt);
    let mut mark = vec![usize::MAX; g.blocks.len()];
    let name = |v: &[usize]| -> Vec<BlockId> { v.iter().map(|&i| g.blocks[i]).collect() };
    let mut out = Vec::new();
    for (h, latches) in g.heads(dt) {
        let body = g.body(h, &latches, &mut mark, h);
        let mut outside = g.of[h].iter().filter(|&&p| mark[p] != h);
        let entering = match (outside.next(), outside.next()) {
            (Some(&p), None) => Some(g.blocks[p]),
            _ => None,
        };
        let mut exits: Vec<usize> = body.iter().flat_map(|&b| cfg.block(g.blocks[b]).successors()).map(|&s| cfg.block(s).index()).filter(|&s| mark[s] != h).collect();
        exits.sort_unstable();
        exits.dedup();
        let body = name(&body);
        out.push(Loop { header: g.blocks[h], latches: name(&latches), inside: body.iter().copied().collect(), body, entering, exits: name(&exits) });
    }
    out.sort_by_key(|l| l.body.len());
    out
}

/// 循环嵌套树（`lps` 是 [`loops`] 的结果）：每块所在的最里层循环，每个循环的直接外层循环（都是 `lps` 的下标）
pub(crate) fn nest(lps: &[Loop]) -> (IdMap<BlockId, usize>, Vec<Option<usize>>) {
    let mut inner: IdMap<BlockId, usize> = IdMap::default();
    let mut parent: Vec<Option<usize>> = vec![None; lps.len()];
    // 块少的先来：块第一次被认领的就是最里层；已被认领的块，把它所在那棵树的根挂到当前循环下
    for (i, l) in lps.iter().enumerate() {
        for &b in &l.body {
            let Some(&(mut k)) = inner.get(&b) else {
                inner.insert(b, i);
                continue;
            };
            while let Some(p) = parent[k] {
                k = p;
            }
            if k != i {
                parent[k] = Some(i);
            }
        }
    }
    (inner, parent)
}

/// `from` 块的终结符经唯一一条边跳到 `to` 时传的操作数；有多条边或查不到分支行为时为 `None`
pub(crate) fn edge_operands(ssa: &StaticSingleAssignment<'_>, branches: Branches<'_>, from: BlockId, to: BlockId) -> Option<(OpId, usize, Vec<ValueId>)> {
    let term = ssa.block(from).last_op()?;
    let mut slots = ssa.op(term).successors().iter().enumerate().filter(|&(_, &s)| s == to).map(|(i, _)| i);
    let i = slots.next()?;
    if slots.next().is_some() {
        return None;
    }
    let ops = branches.operands(ssa, term, i)?;
    Some((term, i, ops))
}

/// `op`（可能在嵌套的 region 里）在 region `r` 里所在的块
pub(crate) fn block_in(ssa: &StaticSingleAssignment<'_>, mut op: OpId, r: RegionId) -> Option<BlockId> {
    loop {
        let b = ssa.op(op).parent_block()?;
        if ssa.block(b).parent() == Some(r) {
            return Some(b);
        }
        op = ssa.block(b).parent_op()?;
    }
}

/// 各自然循环的（头，块）：同一个头的每条回边各算一个（头与不经过头能走到这条回边起点的块）；寄存器分配的冷边外移按单条回边判断。
/// 次序同 [`loops`]
pub(crate) fn natural_loops<S: AsRef<ControlFlowGraph>>(cfg: &ControlFlowGraph, dt: &DominatorTree<S>) -> Vec<(BlockId, BTreeSet<BlockId>)> {
    let g = Preds::new(cfg, dt);
    let mut mark = vec![usize::MAX; g.blocks.len()];
    let mut round = 0;
    loops(cfg, dt)
        .iter()
        .flat_map(|l| l.latches.iter().map(|&b| (l.header, b)))
        .map(|(h, b)| {
            round += 1;
            let body = g.body(cfg.block(h).index(), &[cfg.block(b).index()], &mut mark, round);
            (h, body.into_iter().map(|i| g.blocks[i]).collect())
        })
        .collect()
}
