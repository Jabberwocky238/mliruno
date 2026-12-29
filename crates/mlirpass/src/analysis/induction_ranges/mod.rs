//! 归纳变量的无符号范围 [`InductionRanges`]：由循环的初值、步长、出口条件与支配处的条件推出值的上下界，据此定出
//! `icmp` 的结果。只管 llvm 方言的循环；各值的通用范围见 [`IntRanges`](super::IntRanges)。

use crate::consts::CtxBuild;
use alloc::collections::BTreeMap;
use alloc::vec::Vec;

use mlircontext::{BlockId, IdMap, IdSet, OpId, RegionId, ValueId, Context};
use mlirformat::ApInt;
use mlirformat::dialects::llvm::{self, ICmpPredicate};
use mlircontext::{Def, StaticSingleAssignment};
use mlirformat::ConstQuery;

use super::{block_in, edge_operands, loops, Cfg};
use crate::BranchTable;

/// 无符号闭区间
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Range {
    lo: u64,
    hi: u64,
}

impl Range {
    fn full(w: u32) -> Self {
        Self { lo: 0, hi: ApInt::low_bits(u64::MAX, w) }
    }

    fn one(k: u64) -> Self {
        Self { lo: k, hi: k }
    }

    /// 交；空（走不到）时为 `None`
    fn meet(self, o: Self) -> Option<Self> {
        let r = Self { lo: self.lo.max(o.lo), hi: self.hi.min(o.hi) };
        (r.lo <= r.hi).then_some(r)
    }

    fn join(self, o: Self) -> Self {
        Self { lo: self.lo.min(o.lo), hi: self.hi.max(o.hi) }
    }

    /// 都不超过有符号最大值（有符号比较等同无符号）
    fn nonneg(self, w: u32) -> bool {
        self.hi <= ApInt::low_bits(u64::MAX, w) >> 1
    }
}

/// 有符号谓词换成无符号的（两边都非负时用）
fn unsigned(p: ICmpPredicate) -> ICmpPredicate {
    match p {
        ICmpPredicate::Slt => ICmpPredicate::Ult,
        ICmpPredicate::Sle => ICmpPredicate::Ule,
        ICmpPredicate::Sgt => ICmpPredicate::Ugt,
        ICmpPredicate::Sge => ICmpPredicate::Uge,
        p => p,
    }
}

/// `a p b` 由范围定得出时的结果
fn decide(p: ICmpPredicate, a: Range, b: Range, w: u32) -> Option<bool> {
    let p = if a.nonneg(w) && b.nonneg(w) { unsigned(p) } else { p };
    match p {
        ICmpPredicate::Eq => {
            if a.lo == a.hi && a == b {
                Some(true)
            } else {
                a.meet(b).is_none().then_some(false)
            }
        }
        ICmpPredicate::Ne => decide(ICmpPredicate::Eq, a, b, w).map(|x| !x),
        ICmpPredicate::Ult => {
            if a.hi < b.lo {
                Some(true)
            } else {
                (a.lo >= b.hi).then_some(false)
            }
        }
        ICmpPredicate::Ule => {
            if a.hi <= b.lo {
                Some(true)
            } else {
                (a.lo > b.hi).then_some(false)
            }
        }
        ICmpPredicate::Ugt => decide(ICmpPredicate::Ult, b, a, w),
        ICmpPredicate::Uge => decide(ICmpPredicate::Ule, b, a, w),
        _ => None,
    }
}

/// 递归深度
const DEPTH: u32 = 8;

/// 累加器增长链的深度
const GROWTH_DEPTH: u32 = 6;

pub(crate) struct InductionRanges<'s, 'a> {
    ssa: &'s StaticSingleAssignment<'a>,
    cfg: &'s Cfg,
    region: RegionId,
    branches: &'s BranchTable,
    /// 块序号 → 进它时成立的条件（`icmp` 的结果，真 / 假）：只有一个前驱、由 `cond_br` 的一边进来
    edge: Vec<Option<(ValueId, bool)>>,
    /// 循环头 → （从外面进来的块，回边起点）
    headers: IdMap<BlockId, (usize, Vec<usize>)>,
    /// 归纳变量的范围（算过的）；算着的记在 `busy`
    ivs: IdMap<ValueId, Option<Range>>,
    /// 计数变量（每条回边都加同号常量、已证不回绕）→ 最小步长的绝对值
    steps: IdMap<ValueId, u64>,
    busy: IdSet<ValueId>,
    /// `growth` 正在穿过的内层循环头块参数
    growing: IdSet<ValueId>,
    /// 算过的 `range(v, b, depth)`（不记的话条件链上层层递归是指数级的）
    memo: BTreeMap<(ValueId, usize, u32), Option<Range>>,
}

impl<'s, 'a> InductionRanges<'s, 'a> {
    pub(crate) fn new(ssa: &'s StaticSingleAssignment<'a>, cfg: &'s Cfg, region: RegionId, branches: &'s BranchTable) -> Self {
        let edge = (0..cfg.blocks.len())
            .map(|d| {
                let [p] = cfg.preds[d].as_slice() else { return None };
                let t = ssa.block(cfg.blocks[*p]).last_op()?;
                let br = ssa.op(t).get::<llvm::CondBrOp>()?;
                if br.true_dest == br.false_dest || !ssa.value(br.condition).defining_op().is_some_and(|o| ssa.op(o).is::<llvm::ICmpOp>()) {
                    return None;
                }
                Some((br.condition, br.true_dest == cfg.blocks[d]))
            })
            .collect();
        let mut headers = IdMap::default();
        for l in loops(cfg) {
            if let Some(e) = l.entering(cfg) {
                headers.insert(cfg.blocks[l.header], (e, l.latches.clone()));
            }
        }
        Self { ssa, cfg, region, branches, edge, headers, ivs: IdMap::default(), steps: IdMap::default(), busy: IdSet::default(), growing: IdSet::default(), memo: BTreeMap::new() }
    }

    /// 能定出结果的 `icmp`
    pub(crate) fn decide(mut self, ctx: &Context) -> Vec<(OpId, bool)> {
        let mut out = Vec::new();
        for b in 0..self.cfg.blocks.len() {
            if !self.cfg.reachable(b) {
                continue;
            }
            let ops: Vec<OpId> = self.ssa.block(self.cfg.blocks[b]).ops().collect();
            for o in ops {
                let Some(c) = self.ssa.op(o).get::<llvm::ICmpOp>() else { continue };
                let Some(w) = ctx.scalar_int_width(self.ssa.value(c.lhs).ty()) else { continue };
                if self.ssa.const_u64(c.lhs).is_some() && self.ssa.const_u64(c.rhs).is_some() {
                    continue;
                }
                if let Some(k) = self.overflow_check(ctx, c.predicate, c.lhs, c.rhs, w) {
                    out.push((o, k));
                    continue;
                }
                let (Some(a), Some(r)) = (self.range(ctx, c.lhs, b, DEPTH), self.range(ctx, c.rhs, b, DEPTH)) else { continue };
                if let Some(k) = decide(c.predicate, a, r, w) {
                    out.push((o, k));
                }
            }
        }
        out
    }

    /// `x + y` 与 `x` 的无符号比较：加法不回绕（两边上界之和不超过最大值）时 `x + y ≥ x`
    fn overflow_check(&mut self, ctx: &Context, p: ICmpPredicate, lhs: ValueId, rhs: ValueId, w: u32) -> Option<bool> {
        let (p, sum, x) = if self.is_add_of(lhs, rhs) {
            (p, lhs, rhs)
        } else if self.is_add_of(rhs, lhs) {
            (p.swapped(), rhs, lhs)
        } else {
            return None;
        };
        let add = self.ssa.value(sum).defining::<llvm::AddOp>()?;
        let y = if add.lhs == x { add.rhs } else { add.lhs };
        let bb = self.def_block(sum)?;
        let (rx, ry) = (self.range(ctx, x, bb, DEPTH)?, self.range(ctx, y, bb, DEPTH)?);
        rx.hi.checked_add(ry.hi).filter(|&h| h <= ApInt::low_bits(u64::MAX, w))?;
        match p {
            ICmpPredicate::Ult => Some(false),
            ICmpPredicate::Uge => Some(true),
            ICmpPredicate::Ugt | ICmpPredicate::Ule | ICmpPredicate::Eq | ICmpPredicate::Ne => {
                // x + y 与 x 相等当且仅当 y == 0
                let zero = ry.hi == 0;
                let pos = ry.lo > 0;
                match p {
                    ICmpPredicate::Ugt if pos => Some(true),
                    ICmpPredicate::Ugt if zero => Some(false),
                    ICmpPredicate::Ule if pos => Some(false),
                    ICmpPredicate::Ule if zero => Some(true),
                    ICmpPredicate::Eq if pos => Some(false),
                    ICmpPredicate::Ne if pos => Some(true),
                    _ => None,
                }
            }
            _ => None,
        }
    }

    /// `sum` 是 `x + 某值`
    fn is_add_of(&self, sum: ValueId, x: ValueId) -> bool {
        self.ssa.value(sum).defining::<llvm::AddOp>().is_some_and(|a| a.lhs == x || a.rhs == x)
    }

    /// 回边 `l → hb` 上 `next`（`= iv + c`，`c > 0`）的上界：由回边自己的条件给出
    fn latch_bound(&mut self, ctx: &Context, l: usize, hb: BlockId, v: ValueId, next: ValueId, c: u64, init: Range, w: u32) -> Option<u64> {
        let ssa = self.ssa;
        let t = ssa.block(self.cfg.blocks[l]).last_op()?;
        let br = ssa.op(t).get::<llvm::CondBrOp>()?;
        if br.true_dest == br.false_dest || (br.true_dest != hb && br.false_dest != hb) {
            return None;
        }
        let holds = br.true_dest == hb;
        let cmp = ssa.value(br.condition).defining::<llvm::ICmpOp>()?;
        let max = ApInt::low_bits(u64::MAX, w);
        for (x, add) in [(next, 0), (v, c)] {
            let (p, other) = if cmp.lhs == x && cmp.rhs != x {
                (cmp.predicate, cmp.rhs)
            } else if cmp.rhs == x && cmp.lhs != x {
                (cmp.predicate.swapped(), cmp.lhs)
            } else {
                continue;
            };
            let p = if holds { p } else { p.inverse() };
            let o = self.range(ctx, other, l, DEPTH - 1)?;
            // 步长 1 一路往上：`next != K`、开始时不超过 K - 1，就到不了 K 以上
            if p == ICmpPredicate::Ne && x == next && c == 1 && o.lo == o.hi && init.hi < o.lo {
                return Some(o.lo - 1);
            }
            let hi = narrow(Range::full(w), p, o, w)?.hi;
            if hi < max {
                return hi.checked_add(add).filter(|&h| h <= max);
            }
        }
        None
    }

    /// `x` 最多比 `v`（循环头 `hb` 的块参数）大多少（假定一路不回绕，由调用者验证）：`x` 是 `v`；`a + s`（`s` 的
    /// 上界已知）；只经由前驱边传来的块参数；内层循环头的块参数（进入值的增长 + 内层次数 · 每圈增长）
    fn growth(&mut self, ctx: &Context, x: ValueId, v: ValueId, hb: BlockId, depth: u32) -> Option<u64> {
        if x == v {
            return Some(0);
        }
        if depth == 0 {
            return None;
        }
        let ssa = self.ssa;
        if let Some(a) = ssa.value(x).defining::<llvm::AddOp>() {
            let bb = self.def_block(x)?;
            for (p, q) in [(a.lhs, a.rhs), (a.rhs, a.lhs)] {
                if let Some(g) = self.growth(ctx, p, v, hb, depth - 1) {
                    return g.checked_add(self.range(ctx, q, bb, DEPTH - 1)?.hi);
                }
            }
            return None;
        }
        let Def::Arg(b, j) = ssa.value(x).def() else { return None };
        if b == hb {
            return None;
        }
        let j = j as usize;
        if let Some((e, latches)) = self.headers.get(&b).cloned() {
            if !self.growing.insert(x) {
                return None;
            }
            let r = (|| {
                let init = edge_operands(ssa, self.branches, self.cfg.blocks[e], b)?.2.get(j).copied()?;
                let g0 = self.growth(ctx, init, v, hb, depth - 1)?;
                let mut m = 0u64;
                for &l in &latches {
                    let next = edge_operands(ssa, self.branches, self.cfg.blocks[l], b)?.2.get(j).copied()?;
                    m = m.max(self.growth(ctx, next, x, b, depth - 1)?);
                }
                let t = self.trip_bound(ctx, b, x)?;
                g0.checked_add(t.checked_mul(m)?)
            })();
            self.growing.remove(&x);
            return r;
        }
        let bi = self.cfg.index(b)?;
        let mut g = 0;
        for p in self.cfg.preds[bi].clone() {
            let op = edge_operands(ssa, self.branches, self.cfg.blocks[p], b)?.2.get(j).copied()?;
            g = g.max(self.growth(ctx, op, v, hb, depth - 1)?);
        }
        Some(g)
    }

    /// 循环头 `hb` 最多执行几次：同一循环头里不回绕的计数变量 `(hi - lo) / 步长 + 1` 取最小
    fn trip_bound(&mut self, ctx: &Context, hb: BlockId, except: ValueId) -> Option<u64> {
        let args = self.ssa.block(hb).args().to_vec();
        let mut best: Option<u64> = None;
        for a in args {
            if a == except || self.busy.contains(&a) {
                continue;
            }
            let Some(w) = ctx.scalar_int_width(self.ssa.value(a).ty()) else { continue };
            let Some(r) = self.induction(ctx, a, w) else { continue };
            let Some(&step) = self.steps.get(&a) else { continue };
            // 区间可能覆盖整个 u64：次数放不下就不用它
            let Some(t) = r.hi.checked_sub(r.lo).and_then(|d| (d / step).checked_add(1)) else { continue };
            best = Some(best.map_or(t, |b| b.min(t)));
        }
        best
    }

    /// 定义 `v` 的块（region 顶层）
    fn def_block(&self, v: ValueId) -> Option<usize> {
        let b = match self.ssa.value(v).def() {
            Def::Result(o, _) => block_in(self.ssa, o, self.region)?,
            Def::Arg(b, _) => b,
            Def::Forward(_) => return None,
        };
        self.cfg.index(b)
    }

    /// `v` 在块 `b` 里的范围；走不到时为 `None`
    fn range(&mut self, ctx: &Context, v: ValueId, b: usize, depth: u32) -> Option<Range> {
        let w = ctx.scalar_int_width(self.ssa.value(v).ty())?;
        if let Some(r) = self.memo.get(&(v, b, depth)) {
            return *r;
        }
        let base = if depth == 0 { Range::full(w) } else { self.base(ctx, v, b, w, depth - 1) };
        let r = self.facts(ctx, v, b, base, w, depth);
        self.memo.insert((v, b, depth), r);
        r
    }

    /// 支配链上的条件收窄 `r`
    fn facts(&mut self, ctx: &Context, v: ValueId, b: usize, mut r: Range, w: u32, depth: u32) -> Option<Range> {
        let mut d = Some(b);
        while let Some(x) = d {
            if let Some((cond, holds)) = self.edge[x] {
                let c = self.ssa.value(cond).defining::<llvm::ICmpOp>().expect("icmp");
                let (p, other) = if c.lhs == v && c.rhs != v {
                    (c.predicate, c.rhs)
                } else if c.rhs == v && c.lhs != v {
                    (c.predicate.swapped(), c.lhs)
                } else {
                    d = self.cfg.idom(x);
                    continue;
                };
                let p = if holds { p } else { p.inverse() };
                let o = if depth == 0 { self.ssa.const_u64(other).map_or(Range::full(w), Range::one) } else { self.range(ctx, other, x, depth - 1)? };
                r = narrow(r, p, o, w)?;
            }
            d = self.cfg.idom(x);
        }
        Some(r)
    }

    /// 按定义算的范围（不看 `v` 自己的支配条件）
    fn base(&mut self, ctx: &Context, v: ValueId, b: usize, w: u32, depth: u32) -> Range {
        let full = Range::full(w);
        if let Some(k) = self.ssa.const_u64(v) {
            return Range::one(k);
        }
        let ssa = self.ssa;
        let Some(o) = ssa.value(v).defining_op() else {
            return self.induction(ctx, v, w).unwrap_or(full);
        };
        let op = ssa.op(o);
        let max = ApInt::low_bits(u64::MAX, w);
        if let Some(z) = op.get::<llvm::ZExtOp>() {
            return self.range(ctx, z.arg, b, depth).unwrap_or(full);
        }
        if let Some(a) = op.get::<llvm::AddOp>() {
            let (Some(x), Some(y)) = (self.range(ctx, a.lhs, b, depth), self.range(ctx, a.rhs, b, depth)) else { return full };
            // 加负常量 = 减
            for (x, y) in [(x, y), (y, x)] {
                if y.lo == y.hi && y.lo > max >> 1 {
                    let d = ApInt::low_bits(y.lo.wrapping_neg(), w);
                    return if x.lo >= d { Range { lo: x.lo - d, hi: x.hi - d } } else { full };
                }
            }
            return match (x.hi.checked_add(y.hi), x.lo.checked_add(y.lo)) {
                (Some(hi), Some(lo)) if hi <= max => Range { lo, hi },
                _ => full,
            };
        }
        if let Some(s) = op.get::<llvm::SubOp>() {
            let (Some(x), Some(y)) = (self.range(ctx, s.lhs, b, depth), self.range(ctx, s.rhs, b, depth)) else { return full };
            return if x.lo >= y.hi { Range { lo: x.lo - y.hi, hi: x.hi - y.lo } } else { full };
        }
        if let Some(a) = op.get::<llvm::AndOp>() {
            let m = [a.lhs, a.rhs].iter().filter_map(|&x| ssa.const_u64(x)).min();
            let x = self.range(ctx, a.lhs, b, depth).unwrap_or(full);
            let y = self.range(ctx, a.rhs, b, depth).unwrap_or(full);
            let hi = x.hi.min(y.hi).min(m.unwrap_or(max));
            return Range { lo: 0, hi };
        }
        if let Some(u) = op.get::<llvm::URemOp>() {
            let Some(k) = ssa.const_u64(u.rhs).filter(|&k| k != 0) else { return full };
            let x = self.range(ctx, u.lhs, b, depth).unwrap_or(full);
            return if x.hi < k { x } else { Range { lo: 0, hi: k - 1 } };
        }
        if let Some(u) = op.get::<llvm::UDivOp>() {
            let Some(k) = ssa.const_u64(u.rhs).filter(|&k| k != 0) else { return full };
            let x = self.range(ctx, u.lhs, b, depth).unwrap_or(full);
            return Range { lo: x.lo / k, hi: x.hi / k };
        }
        if let Some(u) = op.get::<llvm::LShrOp>() {
            let Some(k) = ssa.const_u64(u.rhs).filter(|&k| k < u64::from(w)) else { return full };
            let x = self.range(ctx, u.lhs, b, depth).unwrap_or(full);
            return Range { lo: x.lo >> k, hi: x.hi >> k };
        }
        if let Some(s) = op.get::<llvm::SelectOp>() {
            let (Some(x), Some(y)) = (self.range(ctx, s.true_value, b, depth), self.range(ctx, s.false_value, b, depth)) else { return full };
            return x.join(y);
        }
        full
    }

    /// 循环头的块参数 `v` 是归纳变量时的范围
    fn induction(&mut self, ctx: &Context, v: ValueId, w: u32) -> Option<Range> {
        if let Some(r) = self.ivs.get(&v) {
            return *r;
        }
        if !self.busy.insert(v) {
            return None;
        }
        let r = self.induction_uncached(ctx, v, w);
        self.busy.remove(&v);
        self.ivs.insert(v, r);
        r
    }

    fn induction_uncached(&mut self, ctx: &Context, v: ValueId, w: u32) -> Option<Range> {
        let ssa = self.ssa;
        let Def::Arg(hb, j) = ssa.value(v).def() else { return None };
        let (e, latches) = self.headers.get(&hb)?.clone();
        let j = j as usize;
        let init = edge_operands(ssa, self.branches, self.cfg.blocks[e], hb)?.2.get(j).copied()?;
        let init_r = self.range(ctx, init, e, DEPTH - 1)?;
        let mut r = init_r;
        let max = ApInt::low_bits(u64::MAX, w);
        let mut up: Option<bool> = None;
        let mut step = u64::MAX;
        // 只由回边条件定上界的递增步长（最后要验证不回绕）
        let mut unchecked = 0;
        // 累加器：回边上加的不是常量时，每次最多加多少
        let mut acc_step: Option<u64> = None;
        for &l in &latches {
            let next = edge_operands(ssa, self.branches, self.cfg.blocks[l], hb)?.2.get(j).copied()?;
            let c = ssa.value(next).defining::<llvm::AddOp>().and_then(|a| if a.lhs == v { ssa.const_u64(a.rhs) } else if a.rhs == v { ssa.const_u64(a.lhs) } else { None });
            let Some(c) = c else {
                // 累加器：回边上的值比 v 最多大多少
                let g = self.growth(ctx, next, v, hb, GROWTH_DEPTH)?;
                if up == Some(false) {
                    return None;
                }
                up = Some(true);
                acc_step = Some(acc_step.unwrap_or(0).max(g));
                continue;
            };
            let ab = self.def_block(next)?;
            let inc = c != 0 && c <= max >> 1;
            if c == 0 || up.is_some_and(|u| u != inc) {
                return None;
            }
            up = Some(inc);
            // 算 iv + C 的地方 iv 的范围：只看支配条件
            let at = self.facts(ctx, v, ab, Range::full(w), w, DEPTH - 1)?;
            if inc {
                step = step.min(c);
                acc_step = acc_step.map(|a| a.max(c));
                let by_facts = at.hi.checked_add(c).filter(|&h| h <= max);
                let by_edge = self.latch_bound(ctx, l, hb, v, next, c, init_r, w);
                let hi = match (by_facts, by_edge) {
                    (Some(a), Some(b)) => a.min(b),
                    (Some(a), None) => a,
                    (None, Some(b)) => {
                        unchecked = unchecked.max(c);
                        b
                    }
                    (None, None) => {
                        // 也许是累加器式的（常量步长、循环次数由别的变量定）
                        acc_step = Some(acc_step.unwrap_or(0).max(c));
                        continue;
                    }
                };
                r.hi = r.hi.max(hi);
            } else {
                let d = ApInt::low_bits(c.wrapping_neg(), w);
                step = step.min(d);
                let lo = at.lo.checked_sub(d)?;
                r.lo = r.lo.min(lo);
            }
        }
        if let Some(m) = acc_step {
            // 循环头最多执行 T 次：最多经过 T - 1 次回边
            // 每一圈里的中间值都不超过 v + m，最后一圈也不回绕才保证一路单调
            let t = self.trip_bound(ctx, hb, v)?;
            init_r.hi.checked_add(t.checked_mul(m)?).filter(|&h| h <= max)?;
            let hi = init_r.hi + (t - 1) * m;
            return Some(Range { lo: init_r.lo, hi: hi.max(r.hi) });
        }
        if unchecked > 0 && r.hi.checked_add(unchecked).is_none_or(|h| h > max) {
            return None;
        }
        if step != u64::MAX {
            self.steps.insert(v, step);
        }
        Some(r)
    }
}

/// `v p o`（`v` 当前范围 `r`）成立时收窄 `r`
fn narrow(r: Range, p: ICmpPredicate, o: Range, w: u32) -> Option<Range> {
    let max = ApInt::low_bits(u64::MAX, w);
    let smax = max >> 1;
    let p = if r.nonneg(w) && o.nonneg(w) { unsigned(p) } else { p };
    let bound = match p {
        ICmpPredicate::Eq => o,
        ICmpPredicate::Ne => {
            if o.lo == o.hi && r.lo == o.lo {
                Range { lo: r.lo.checked_add(1)?, hi: r.hi }
            } else if o.lo == o.hi && r.hi == o.lo {
                Range { lo: r.lo, hi: r.hi.checked_sub(1)? }
            } else {
                r
            }
        }
        ICmpPredicate::Ult => Range { lo: 0, hi: o.hi.checked_sub(1)? },
        ICmpPredicate::Ule => Range { lo: 0, hi: o.hi },
        ICmpPredicate::Ugt => Range { lo: o.lo.checked_add(1).filter(|&x| x <= max)?, hi: max },
        ICmpPredicate::Uge => Range { lo: o.lo, hi: max },
        // 另一边非负时：v >s o 推出 v 非负且 > o
        ICmpPredicate::Sgt if o.nonneg(w) => Range { lo: o.lo.checked_add(1).filter(|&x| x <= smax)?, hi: smax },
        ICmpPredicate::Sge if o.nonneg(w) => Range { lo: o.lo, hi: smax },
        _ => r,
    };
    r.meet(bound)
}
