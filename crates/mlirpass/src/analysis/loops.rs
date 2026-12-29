//! llvm 方言控制流图上的自然循环（循环优化共用）：块的前驱后继、支配关系、回边、循环体、入口边、出口。
//! 块用 region 里的序号表示，0 为入口。

use alloc::vec;
use alloc::vec::Vec;

use mlircontext::{BlockId, IdMap, OpId, RegionId, ValueId};
use mlirformat::ConstQuery;
use mlirformat::dialects::llvm;
use mlirformat::SsaCfg;

use moremath::DomTree;

use crate::layout::{gep_offset, LlvmLayout, P64};
use crate::BranchTable;

/// 一个 region 的控制流图
pub(crate) struct Cfg {
    pub(crate) blocks: Vec<BlockId>,
    pub(crate) succs: Vec<Vec<usize>>,
    pub(crate) preds: Vec<Vec<usize>>,
    /// 支配树（块序号）
    dom: DomTree,
    index: IdMap<BlockId, usize>,
}

/// 一个 region 的控制流图（按序号）：[`Cfg`] 与驱动缓存的 [`DomFacts`](crate::behaviors::DomFacts) 都能给；只看可达性的
/// 地方对两者结果相同（DomFacts 的后继没去重，重复边不影响可达性）
pub(crate) trait Flow {
    fn len(&self) -> usize;
    fn succs(&self, i: usize) -> &[usize];
    fn preds(&self, i: usize) -> &[usize];
    fn block(&self, i: usize) -> BlockId;
}

impl Flow for Cfg {
    fn len(&self) -> usize {
        self.blocks.len()
    }
    fn succs(&self, i: usize) -> &[usize] {
        &self.succs[i]
    }
    fn preds(&self, i: usize) -> &[usize] {
        &self.preds[i]
    }
    fn block(&self, i: usize) -> BlockId {
        self.blocks[i]
    }
}

impl Flow for crate::behaviors::DomFacts {
    fn len(&self) -> usize {
        crate::behaviors::DomFacts::len(self)
    }
    fn succs(&self, i: usize) -> &[usize] {
        crate::behaviors::DomFacts::succs(self, i)
    }
    fn preds(&self, i: usize) -> &[usize] {
        crate::behaviors::DomFacts::preds(self, i)
    }
    fn block(&self, i: usize) -> BlockId {
        crate::behaviors::DomFacts::block(self, i)
    }
}

impl Cfg {
    pub(crate) fn new(ssa: &SsaCfg<'_>, r: RegionId) -> Option<Self> {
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
        let dom = DomTree::new(&succs[..], 0);
        Some(Self { blocks, succs, preds, dom, index })
    }

    /// 块 `b` 的序号
    pub(crate) fn index(&self, b: BlockId) -> Option<usize> {
        self.index.get(&b).copied()
    }

    /// 从入口走得到
    pub(crate) fn reachable(&self, b: usize) -> bool {
        self.dom.reachable(b)
    }

    /// `b` 的直接支配者（入口和走不到的块为 `None`）
    pub(crate) fn idom(&self, b: usize) -> Option<usize> {
        self.dom.idom(b)
    }

    /// `a` 支配 `b`（都走得到）
    pub(crate) fn dominates(&self, a: usize, b: usize) -> bool {
        self.dom.dominates(a, b)
    }

    /// `blocks` 按支配树先序排好（先定义后使用）
    pub(crate) fn dom_order(&self, blocks: &[usize]) -> Vec<usize> {
        let mut v = blocks.to_vec();
        v.sort_by_key(|&b| self.dom.preorder(b).unwrap_or(usize::MAX));
        v
    }
}

/// 自然循环
pub(crate) struct Loop {
    pub(crate) header: usize,
    /// 回边的起点
    pub(crate) latches: Vec<usize>,
    /// 循环里的块（含头），升序
    pub(crate) body: Vec<usize>,
}

impl Loop {
    pub(crate) fn contains(&self, b: usize) -> bool {
        self.body.binary_search(&b).is_ok()
    }

    /// 从循环外进头的唯一前驱
    pub(crate) fn entering(&self, cfg: &Cfg) -> Option<usize> {
        let mut outside = cfg.preds[self.header].iter().copied().filter(|&p| !self.contains(p) && cfg.reachable(p));
        let p = outside.next()?;
        outside.next().is_none().then_some(p)
    }

    /// 回边 `latch` → 头 这一条回边自己的循环体：头与不经过头能走到 `latch` 的（走得到的）块，升序。
    /// 同一个头的各条回边分开算（寄存器分配的冷边外移按单条回边的循环判断）；[`Loop::body`] 是它们的并
    pub(crate) fn latch_body(&self, cfg: &Cfg, latch: usize) -> Vec<usize> {
        let mut seen = vec![false; cfg.blocks.len()];
        seen[self.header] = true;
        let mut body = vec![self.header];
        let mut stack = vec![latch];
        while let Some(x) = stack.pop() {
            if seen[x] {
                continue;
            }
            seen[x] = true;
            body.push(x);
            stack.extend(cfg.preds[x].iter().copied().filter(|&p| cfg.reachable(p) && !seen[p]));
        }
        body.sort_unstable();
        body
    }

    /// 出口：循环外、有循环里前驱的块，升序
    pub(crate) fn exits(&self, cfg: &Cfg) -> Vec<usize> {
        let mut v: Vec<usize> = self.body.iter().flat_map(|&b| cfg.succs[b].iter().copied()).filter(|&s| !self.contains(s)).collect();
        v.sort_unstable();
        v.dedup();
        v
    }
}

/// 全部自然循环，里层（块少）的在前。每个循环只走自己的块（标记数组按轮次复用，不按块数清零 / 扫描），
/// 总代价是各循环体大小之和（dev 档的大函数头多、块多，按头 × 块数会卡死）
pub(crate) fn loops(cfg: &Cfg) -> Vec<Loop> {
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
pub(crate) fn nest(cfg: &Cfg, lps: &[Loop]) -> (Vec<Option<usize>>, Vec<Option<usize>>) {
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
pub(crate) fn edge_operands(ssa: &SsaCfg<'_>, branches: &BranchTable, from: BlockId, to: BlockId) -> Option<(OpId, usize, Vec<ValueId>)> {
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
pub(crate) fn block_in(ssa: &SsaCfg<'_>, mut op: OpId, r: RegionId) -> Option<BlockId> {
    loop {
        let b = ssa.op(op).parent_block()?;
        if ssa.block(b).parent() == Some(r) {
            return Some(b);
        }
        op = ssa.block(b).parent_op()?;
    }
}

/// `v` 是 `base + C`（`llvm.add`，常量在哪边都行）时的 `C`；`v == base` 时为 0
pub(crate) fn offset_from(ssa: &SsaCfg<'_>, v: ValueId, base: ValueId) -> Option<u64> {
    if v == base {
        return Some(0);
    }
    let a = ssa.value(v).defining::<llvm::AddOp>()?;
    if a.lhs == base {
        ssa.const_u64(a.rhs)
    } else if a.rhs == base {
        ssa.const_u64(a.lhs)
    } else {
        None
    }
}

/// `v` 是 `base` 加常量字节偏移（常量下标的 `getelementptr`，可多层）时的偏移；`v == base` 时为 0
pub(crate) fn ptr_offset(ssa: &SsaCfg<'_>, mut v: ValueId, base: ValueId) -> Option<i64> {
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
pub(crate) fn pointer_exit(ssa: &SsaCfg<'_>, cmp: &llvm::ICmpOp, args: &[ValueId], init: &[ValueId], next: &[ValueId]) -> Option<(usize, u64, u64)> {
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
