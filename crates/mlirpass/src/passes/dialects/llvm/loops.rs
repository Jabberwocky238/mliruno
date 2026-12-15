//! llvm 方言控制流图上的自然循环（循环优化共用）：块的前驱后继、支配关系、回边、循环体、入口边、出口。
//! 块用 region 里的序号表示，0 为入口。

use alloc::vec;
use alloc::vec::Vec;

use mlircontext::{BlockId, IdMap, OpId, RegionId, ValueId};
use mlirformat::dialects::llvm;
use mlirformat::SsaCfg;

use super::super::super::transforms::Dominators;
use super::instcombine::cint;
use crate::alias::{gep_offset, LlvmLayout, P64};
use crate::BranchTable;

/// 一个 region 的控制流图
pub(super) struct Cfg {
    pub(super) blocks: Vec<BlockId>,
    pub(super) succs: Vec<Vec<usize>>,
    pub(super) preds: Vec<Vec<usize>>,
    idom: Vec<Option<usize>>,
    /// 支配树的先序 / 后序编号（判支配用）
    pre: Vec<usize>,
    post: Vec<usize>,
    index: IdMap<BlockId, usize>,
}

impl Cfg {
    pub(super) fn new(ssa: &SsaCfg<'_>, r: RegionId) -> Option<Self> {
        let blocks = ssa.region(r).blocks().to_vec();
        if blocks.is_empty() {
            return None;
        }
        let index: IdMap<BlockId, usize> = blocks.iter().enumerate().map(|(i, &b)| (b, i)).collect();
        let succs: Vec<Vec<usize>> = blocks
            .iter()
            .map(|&b| {
                let mut v: Vec<usize> = ssa.block(b).last_op().map_or_else(Vec::new, |o| ssa.op(o).successors().iter().filter_map(|s| index.get(s).copied()).collect());
                v.sort_unstable();
                v.dedup();
                v
            })
            .collect();
        let mut preds = vec![Vec::new(); blocks.len()];
        for (v, ss) in succs.iter().enumerate() {
            for &s in ss {
                preds[s].push(v);
            }
        }
        let dom = Dominators::new(&succs);
        let children = dom.children();
        let (mut pre, mut post) = (vec![usize::MAX; blocks.len()], vec![usize::MAX; blocks.len()]);
        let (mut a, mut b) = (0, 0);
        let mut stack = vec![(0usize, 0usize)];
        pre[0] = a;
        a += 1;
        while let Some((v, i)) = stack.pop() {
            if let Some(&c) = children[v].get(i) {
                stack.push((v, i + 1));
                pre[c] = a;
                a += 1;
                stack.push((c, 0));
            } else {
                post[v] = b;
                b += 1;
            }
        }
        Some(Self { blocks, succs, preds, idom: dom.idom, pre, post, index })
    }

    /// 块 `b` 的序号
    pub(super) fn index(&self, b: BlockId) -> Option<usize> {
        self.index.get(&b).copied()
    }

    /// 从入口走得到
    pub(super) fn reachable(&self, b: usize) -> bool {
        self.idom[b].is_some()
    }

    /// `b` 的直接支配者（入口和走不到的块为 `None`）
    pub(super) fn idom(&self, b: usize) -> Option<usize> {
        self.idom[b].filter(|&d| d != b)
    }

    /// `a` 支配 `b`（都走得到）
    pub(super) fn dominates(&self, a: usize, b: usize) -> bool {
        self.reachable(a) && self.reachable(b) && self.pre[a] <= self.pre[b] && self.post[b] <= self.post[a]
    }

    /// `blocks` 按支配树先序排好（先定义后使用）
    pub(super) fn dom_order(&self, blocks: &[usize]) -> Vec<usize> {
        let mut v = blocks.to_vec();
        v.sort_by_key(|&b| self.pre[b]);
        v
    }
}

/// 自然循环
pub(super) struct Loop {
    pub(super) header: usize,
    /// 回边的起点
    pub(super) latches: Vec<usize>,
    /// 循环里的块（含头），升序
    pub(super) body: Vec<usize>,
}

impl Loop {
    pub(super) fn contains(&self, b: usize) -> bool {
        self.body.binary_search(&b).is_ok()
    }

    /// 从循环外进头的唯一前驱
    pub(super) fn entering(&self, cfg: &Cfg) -> Option<usize> {
        let mut outside = cfg.preds[self.header].iter().copied().filter(|&p| !self.contains(p) && cfg.reachable(p));
        let p = outside.next()?;
        outside.next().is_none().then_some(p)
    }

    /// 出口：循环外、有循环里前驱的块，升序
    pub(super) fn exits(&self, cfg: &Cfg) -> Vec<usize> {
        let mut v: Vec<usize> = self.body.iter().flat_map(|&b| cfg.succs[b].iter().copied()).filter(|&s| !self.contains(s)).collect();
        v.sort_unstable();
        v.dedup();
        v
    }
}

/// 全部自然循环，里层（块少）的在前。每个循环只走自己的块（标记数组按轮次复用，不按块数清零 / 扫描），
/// 总代价是各循环体大小之和（dev 档的大函数头多、块多，按头 × 块数会卡死）
pub(super) fn loops(cfg: &Cfg) -> Vec<Loop> {
    let n = cfg.blocks.len();
    let mut out = Vec::new();
    let mut mark = vec![usize::MAX; n];
    for h in 0..n {
        if !cfg.reachable(h) {
            continue;
        }
        let latches: Vec<usize> = cfg.preds[h].iter().copied().filter(|&p| cfg.dominates(h, p)).collect();
        if latches.is_empty() {
            continue;
        }
        mark[h] = h;
        let mut body = vec![h];
        let mut stack = latches.clone();
        while let Some(x) = stack.pop() {
            if mark[x] == h {
                continue;
            }
            mark[x] = h;
            body.push(x);
            stack.extend(cfg.preds[x].iter().copied().filter(|&p| cfg.reachable(p) && mark[p] != h));
        }
        body.sort_unstable();
        out.push(Loop { header: h, latches, body });
    }
    out.sort_by_key(|l| l.body.len());
    out
}

/// 循环嵌套树（`lps` 是 [`loops`] 的结果）：每块所在的最里层循环，每个循环的直接外层循环（都是 `lps` 的下标）
pub(super) fn nest(cfg: &Cfg, lps: &[Loop]) -> (Vec<Option<usize>>, Vec<Option<usize>>) {
    let mut inner = vec![None; cfg.blocks.len()];
    let mut parent: Vec<Option<usize>> = vec![None; lps.len()];
    // 块少的先来：块第一次被认领的就是最里层；已被认领的块，把它所在那棵树的根挂到当前循环下
    for (i, l) in lps.iter().enumerate() {
        for &b in &l.body {
            let Some(mut k) = inner[b] else {
                inner[b] = Some(i);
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
pub(super) fn edge_operands(ssa: &SsaCfg<'_>, branches: &BranchTable, from: BlockId, to: BlockId) -> Option<(OpId, usize, Vec<ValueId>)> {
    let term = ssa.block(from).last_op()?;
    let mut slots = ssa.op(term).successors().iter().enumerate().filter(|&(_, &s)| s == to).map(|(i, _)| i);
    let i = slots.next()?;
    if slots.next().is_some() {
        return None;
    }
    let ops = branches.get(ssa.op(term).data().name())?.operands(ssa, term, i)?;
    Some((term, i, ops))
}

/// `op`（可能在嵌套的 region 里）在 region `r` 里所在的块
pub(super) fn block_in(ssa: &SsaCfg<'_>, mut op: OpId, r: RegionId) -> Option<BlockId> {
    loop {
        let b = ssa.op(op).parent_block()?;
        if ssa.block(b).parent() == Some(r) {
            return Some(b);
        }
        op = ssa.block(b).parent_op()?;
    }
}

/// `v` 是 `base + C`（`llvm.add`，常量在哪边都行）时的 `C`；`v == base` 时为 0
pub(super) fn offset_from(ssa: &SsaCfg<'_>, v: ValueId, base: ValueId) -> Option<u64> {
    if v == base {
        return Some(0);
    }
    let a = ssa.value(v).defining::<llvm::AddOp>()?;
    if a.lhs == base {
        cint(ssa, a.rhs)
    } else if a.rhs == base {
        cint(ssa, a.lhs)
    } else {
        None
    }
}

/// `v` 是 `base` 加常量字节偏移（常量下标的 `getelementptr`，可多层）时的偏移；`v == base` 时为 0
pub(super) fn ptr_offset(ssa: &SsaCfg<'_>, mut v: ValueId, base: ValueId) -> Option<i64> {
    let mut off = 0i64;
    for _ in 0..8 {
        if v == base {
            return Some(off);
        }
        let g = ssa.value(v).defining::<llvm::GEPOp>()?;
        off = off.checked_add(gep_offset(ssa, &g, &LlvmLayout::<P64>::new())?)?;
        v = g.base;
    }
    None
}

/// 指针归纳变量的计数出口（切片迭代器）：循环头块参数 `args[j]` 初值 `init[j]`、回边传 `args[j] + c`，出口比较
/// `icmp eq/ne args[j], init[j] + n`（`n`、`c` 是常量字节偏移、`n` 是 `c` 的正整数倍）；给出（j，c，n）
pub(super) fn pointer_exit(ssa: &SsaCfg<'_>, cmp: &llvm::ICmpOp, args: &[ValueId], init: &[ValueId], next: &[ValueId]) -> Option<(usize, u64, u64)> {
    if !matches!(cmp.predicate, llvm::ICmpPredicate::Eq | llvm::ICmpPredicate::Ne) {
        return None;
    }
    for (x, end) in [(cmp.lhs, cmp.rhs), (cmp.rhs, cmp.lhs)] {
        let Some(j) = args.iter().position(|&a| a == x) else { continue };
        let Some(step) = ptr_offset(ssa, next[j], x).filter(|&c| c > 0) else { continue };
        let Some(n) = ptr_offset(ssa, end, init[j]).filter(|&n| n > 0 && n % step == 0) else { continue };
        return Some((j, u64::try_from(step).ok()?, u64::try_from(n).ok()?));
    }
    None
}
