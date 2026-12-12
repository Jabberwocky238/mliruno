//! `IndVarSimplify`：用归纳变量和支配条件算出的取值范围折掉比较（LLVM `IndVarSimplify` 的 eliminateIVComparisons，
//! 加上 CVP / ConstraintElimination 里按支配条件收窄的部分；mliruno 专有，`llvm-indvars`）。
//!
//! - 范围：无符号区间 `[lo, hi]`（宽度 ≤ 64 的整数）。来源：
//!   - 常量；`zext`、`add` / `sub` 常量（不回绕时）、`and` 常量、`urem` / `udiv` / `lshr` 常量、`select`；
//!   - 归纳变量：循环头的块参数，进入值的范围已知，每条回边上传 `iv + C`（`C` 同号），且算 `iv + C` 的块里
//!     支配条件保证不回绕时，范围是进入值到回边上能到的最远处；
//!   - 支配条件：块的支配链上，某块只有一个前驱、由 `cond_br (icmp ..)` 的一边进来时，这条 `icmp` 在它支配的块里成立。
//! - 每个整数 `icmp`：两边在它所在的块里的范围能定出结果就换成常量（数组边界检查、溢出检查），之后由 instcombine 删分支。

use alloc::collections::BTreeMap;
use alloc::vec::Vec;

use mlircontext::{Attribute, BlockId, IdMap, IdSet, OpId, RegionId, Traits, ValueId};
use mlirformat::dialects::llvm::{self, ICmpPredicate};
use mlirformat::{At, Def, Exec, SsaCfg};

use super::super::super::conversions::Build;
use super::instcombine::{cint, mask, width};
use super::loops::{block_in, edge_operands, loops, Cfg};
use crate::passes::manager::{isolated_children, run_each};
use crate::{BranchTable, Pass, PassCx, PassError};

/// 归纳变量范围折比较
pub struct IndVarSimplify {
    branches: BranchTable,
}

impl Default for IndVarSimplify {
    fn default() -> Self {
        Self::new()
    }
}

impl IndVarSimplify {
    pub fn new() -> Self {
        Self { branches: BranchTable::upstream() }
    }
}

impl Pass for IndVarSimplify {
    fn name(&self) -> &str {
        "llvm-indvars"
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut SsaCfg<'a>, op: OpId, exec: &dyn Exec) -> Result<(), PassError> {
        let ctx = cx.ctx();
        if !ctx.has_trait(ssa.op(op).data(), Traits::IS_ISOLATED_FROM_ABOVE) || ssa.op(op).is::<mlirformat::dialects::builtin::ModuleOp>() {
            let children = isolated_children(ctx, ssa, op);
            return run_each(self, cx, ssa, children, exec);
        }
        for r in ssa.op(op).regions().to_vec() {
            let Some(cfg) = Cfg::new(ssa, r) else { continue };
            let decided = Ranges::new(ssa, &cfg, r, &self.branches).decide();
            for (o, k) in decided {
                let res = ssa.op(o).results()[0];
                let ty = mlircontext::IntoStatic::into_static(ssa.value(res).ty().clone());
                let c = Build::new(ssa, cx.dialects()).value(&llvm::ConstantOp { value: Attribute::Bool(k), res: ty, ..Default::default() }, At::Before(o));
                ssa.value_mut(res).replace_all_uses(c);
                ssa.op_mut(o).erase();
            }
        }
        Ok(())
    }
}

/// 无符号闭区间
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Range {
    lo: u64,
    hi: u64,
}

impl Range {
    fn full(w: u32) -> Self {
        Self { lo: 0, hi: mask(u64::MAX, w) }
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
        self.hi <= mask(u64::MAX, w) >> 1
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

/// 两边交换后的谓词
fn swapped(p: ICmpPredicate) -> ICmpPredicate {
    match p {
        ICmpPredicate::Slt => ICmpPredicate::Sgt,
        ICmpPredicate::Sle => ICmpPredicate::Sge,
        ICmpPredicate::Sgt => ICmpPredicate::Slt,
        ICmpPredicate::Sge => ICmpPredicate::Sle,
        ICmpPredicate::Ult => ICmpPredicate::Ugt,
        ICmpPredicate::Ule => ICmpPredicate::Uge,
        ICmpPredicate::Ugt => ICmpPredicate::Ult,
        ICmpPredicate::Uge => ICmpPredicate::Ule,
        p => p,
    }
}

/// 取反后的谓词
fn inverse(p: ICmpPredicate) -> ICmpPredicate {
    match p {
        ICmpPredicate::Eq => ICmpPredicate::Ne,
        ICmpPredicate::Ne => ICmpPredicate::Eq,
        ICmpPredicate::Slt => ICmpPredicate::Sge,
        ICmpPredicate::Sle => ICmpPredicate::Sgt,
        ICmpPredicate::Sgt => ICmpPredicate::Sle,
        ICmpPredicate::Sge => ICmpPredicate::Slt,
        ICmpPredicate::Ult => ICmpPredicate::Uge,
        ICmpPredicate::Ule => ICmpPredicate::Ugt,
        ICmpPredicate::Ugt => ICmpPredicate::Ule,
        ICmpPredicate::Uge => ICmpPredicate::Ult,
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

struct Ranges<'s, 'a> {
    ssa: &'s SsaCfg<'a>,
    cfg: &'s Cfg,
    region: RegionId,
    branches: &'s BranchTable,
    /// 块序号 → 进它时成立的条件（`icmp` 的结果，真 / 假）：只有一个前驱、由 `cond_br` 的一边进来
    edge: Vec<Option<(ValueId, bool)>>,
    /// 循环头 → （从外面进来的块，回边起点）
    headers: IdMap<BlockId, (usize, Vec<usize>)>,
    /// 归纳变量的范围（算过的）；算着的记在 `busy`
    ivs: IdMap<ValueId, Option<Range>>,
    busy: IdSet<ValueId>,
    /// 算过的 `range(v, b, depth)`（不记的话条件链上层层递归是指数级的）
    memo: BTreeMap<(ValueId, usize, u32), Option<Range>>,
}

impl<'s, 'a> Ranges<'s, 'a> {
    fn new(ssa: &'s SsaCfg<'a>, cfg: &'s Cfg, region: RegionId, branches: &'s BranchTable) -> Self {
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
        Self { ssa, cfg, region, branches, edge, headers, ivs: IdMap::default(), busy: IdSet::default(), memo: BTreeMap::new() }
    }

    /// 能定出结果的 `icmp`
    fn decide(mut self) -> Vec<(OpId, bool)> {
        let mut out = Vec::new();
        for b in 0..self.cfg.blocks.len() {
            if !self.cfg.reachable(b) {
                continue;
            }
            let ops: Vec<OpId> = self.ssa.block(self.cfg.blocks[b]).ops().collect();
            for o in ops {
                let Some(c) = self.ssa.op(o).get::<llvm::ICmpOp>() else { continue };
                let Some(w) = width(self.ssa.value(c.lhs).ty()) else { continue };
                if cint(self.ssa, c.lhs).is_some() && cint(self.ssa, c.rhs).is_some() {
                    continue;
                }
                let (Some(a), Some(r)) = (self.range(c.lhs, b, DEPTH), self.range(c.rhs, b, DEPTH)) else { continue };
                if let Some(k) = decide(c.predicate, a, r, w) {
                    out.push((o, k));
                }
            }
        }
        out
    }

    /// 定义 `v` 的块（region 顶层）
    fn def_block(&self, v: ValueId) -> Option<usize> {
        let b = match self.ssa.value(v).def() {
            Def::Result(o, _) => block_in(self.ssa, o, self.region)?,
            Def::Arg(b, _) => b,
            Def::Forward => return None,
        };
        self.cfg.index(b)
    }

    /// `v` 在块 `b` 里的范围；走不到时为 `None`
    fn range(&mut self, v: ValueId, b: usize, depth: u32) -> Option<Range> {
        let w = width(self.ssa.value(v).ty())?;
        if let Some(r) = self.memo.get(&(v, b, depth)) {
            return *r;
        }
        let base = if depth == 0 { Range::full(w) } else { self.base(v, b, w, depth - 1) };
        let r = self.facts(v, b, base, w, depth);
        self.memo.insert((v, b, depth), r);
        r
    }

    /// 支配链上的条件收窄 `r`
    fn facts(&mut self, v: ValueId, b: usize, mut r: Range, w: u32, depth: u32) -> Option<Range> {
        let mut d = Some(b);
        while let Some(x) = d {
            if let Some((cond, holds)) = self.edge[x] {
                let c = self.ssa.value(cond).defining::<llvm::ICmpOp>().expect("icmp");
                let (p, other) = if c.lhs == v && c.rhs != v {
                    (c.predicate, c.rhs)
                } else if c.rhs == v && c.lhs != v {
                    (swapped(c.predicate), c.lhs)
                } else {
                    d = self.cfg.idom(x);
                    continue;
                };
                let p = if holds { p } else { inverse(p) };
                let o = if depth == 0 { cint(self.ssa, other).map_or(Range::full(w), Range::one) } else { self.range(other, x, depth - 1)? };
                r = narrow(r, p, o, w)?;
            }
            d = self.cfg.idom(x);
        }
        Some(r)
    }

    /// 按定义算的范围（不看 `v` 自己的支配条件）
    fn base(&mut self, v: ValueId, b: usize, w: u32, depth: u32) -> Range {
        let full = Range::full(w);
        if let Some(k) = cint(self.ssa, v) {
            return Range::one(k);
        }
        let ssa = self.ssa;
        let Some(o) = ssa.value(v).defining_op() else {
            return self.induction(v, w).unwrap_or(full);
        };
        let op = ssa.op(o);
        let max = mask(u64::MAX, w);
        if let Some(z) = op.get::<llvm::ZExtOp>() {
            return self.range(z.arg, b, depth).unwrap_or(full);
        }
        if let Some(a) = op.get::<llvm::AddOp>() {
            let (Some(x), Some(y)) = (self.range(a.lhs, b, depth), self.range(a.rhs, b, depth)) else { return full };
            // 加负常量 = 减
            for (x, y) in [(x, y), (y, x)] {
                if y.lo == y.hi && y.lo > max >> 1 {
                    let d = mask(y.lo.wrapping_neg(), w);
                    return if x.lo >= d { Range { lo: x.lo - d, hi: x.hi - d } } else { full };
                }
            }
            return match (x.hi.checked_add(y.hi), x.lo.checked_add(y.lo)) {
                (Some(hi), Some(lo)) if hi <= max => Range { lo, hi },
                _ => full,
            };
        }
        if let Some(s) = op.get::<llvm::SubOp>() {
            let (Some(x), Some(y)) = (self.range(s.lhs, b, depth), self.range(s.rhs, b, depth)) else { return full };
            return if x.lo >= y.hi { Range { lo: x.lo - y.hi, hi: x.hi - y.lo } } else { full };
        }
        if let Some(a) = op.get::<llvm::AndOp>() {
            let m = [a.lhs, a.rhs].iter().filter_map(|&x| cint(ssa, x)).min();
            let x = self.range(a.lhs, b, depth).unwrap_or(full);
            let y = self.range(a.rhs, b, depth).unwrap_or(full);
            let hi = x.hi.min(y.hi).min(m.unwrap_or(max));
            return Range { lo: 0, hi };
        }
        if let Some(u) = op.get::<llvm::URemOp>() {
            let Some(k) = cint(ssa, u.rhs).filter(|&k| k != 0) else { return full };
            let x = self.range(u.lhs, b, depth).unwrap_or(full);
            return if x.hi < k { x } else { Range { lo: 0, hi: k - 1 } };
        }
        if let Some(u) = op.get::<llvm::UDivOp>() {
            let Some(k) = cint(ssa, u.rhs).filter(|&k| k != 0) else { return full };
            let x = self.range(u.lhs, b, depth).unwrap_or(full);
            return Range { lo: x.lo / k, hi: x.hi / k };
        }
        if let Some(u) = op.get::<llvm::LShrOp>() {
            let Some(k) = cint(ssa, u.rhs).filter(|&k| k < u64::from(w)) else { return full };
            let x = self.range(u.lhs, b, depth).unwrap_or(full);
            return Range { lo: x.lo >> k, hi: x.hi >> k };
        }
        if let Some(s) = op.get::<llvm::SelectOp>() {
            let (Some(x), Some(y)) = (self.range(s.true_value, b, depth), self.range(s.false_value, b, depth)) else { return full };
            return x.join(y);
        }
        full
    }

    /// 循环头的块参数 `v` 是归纳变量时的范围
    fn induction(&mut self, v: ValueId, w: u32) -> Option<Range> {
        if let Some(r) = self.ivs.get(&v) {
            return *r;
        }
        if !self.busy.insert(v) {
            return None;
        }
        let r = self.induction_uncached(v, w);
        self.busy.remove(&v);
        self.ivs.insert(v, r);
        r
    }

    fn induction_uncached(&mut self, v: ValueId, w: u32) -> Option<Range> {
        let ssa = self.ssa;
        let Def::Arg(hb, j) = ssa.value(v).def() else { return None };
        let (e, latches) = self.headers.get(&hb)?.clone();
        let j = j as usize;
        let init = edge_operands(ssa, self.branches, self.cfg.blocks[e], hb)?.2.get(j).copied()?;
        let mut r = self.range(init, e, DEPTH - 1)?;
        let max = mask(u64::MAX, w);
        let mut up: Option<bool> = None;
        for l in latches {
            let next = edge_operands(ssa, self.branches, self.cfg.blocks[l], hb)?.2.get(j).copied()?;
            let add = ssa.value(next).defining::<llvm::AddOp>()?;
            let c = if add.lhs == v { cint(ssa, add.rhs)? } else if add.rhs == v { cint(ssa, add.lhs)? } else { return None };
            let inc = c != 0 && c <= max >> 1;
            if c == 0 || up.is_some_and(|u| u != inc) {
                return None;
            }
            up = Some(inc);
            let ab = self.def_block(next)?;
            // 算 iv + C 的地方 iv 的范围：只看支配条件
            let at = self.facts(v, ab, Range::full(w), w, DEPTH - 1)?;
            if inc {
                let hi = at.hi.checked_add(c).filter(|&h| h <= max)?;
                r.hi = r.hi.max(hi);
            } else {
                let d = mask(c.wrapping_neg(), w);
                let lo = at.lo.checked_sub(d)?;
                r.lo = r.lo.min(lo);
            }
        }
        Some(r)
    }
}

/// `v p o`（`v` 当前范围 `r`）成立时收窄 `r`
fn narrow(r: Range, p: ICmpPredicate, o: Range, w: u32) -> Option<Range> {
    let max = mask(u64::MAX, w);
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

#[cfg(test)]
mod tests {
    use mlircontext::Context;
    use mlirformat::{dialect, Dialects};

    use super::*;
    use crate::{InstCombine, PassManager};

    fn run(src: &str) -> String {
        let mut ds = Dialects::new();
        ds.add(dialect!(Builtin));
        ds.add(dialect!(Llvm));
        let mut ctx = Context::new();
        ds.declare_traits(&mut ctx);
        let mut ssa = ds.parse(&ctx, src, &crate::test_exec()).unwrap();
        PassManager::new().add(IndVarSimplify::new()).add(InstCombine::new()).run(PassCx::new(&ctx, &ds), &mut ssa, &crate::test_exec()).unwrap();
        ds.print(&ctx, &ssa, false, &crate::test_exec())
    }

    /// i 从 0 到 23：`i < 47`、`46 - i < 47` 两个边界检查都折掉；`i < n` 不知道 n，留下
    #[test]
    fn bounds_checks() {
        let src = r#"llvm.func @f(%p: !llvm.ptr, %n: i64) -> i64 {
  %c0 = llvm.mlir.constant(0 : i64) : i64
  %c1 = llvm.mlir.constant(1 : i64) : i64
  %c23 = llvm.mlir.constant(23 : i64) : i64
  %c46 = llvm.mlir.constant(46 : i64) : i64
  %c47 = llvm.mlir.constant(47 : i64) : i64
  llvm.br ^bb1(%c0 : i64)
^bb1(%i: i64):
  %lt = llvm.icmp "ult" %i, %c23 : i64
  llvm.cond_br %lt, ^bb2, ^bb6
^bb2:
  %j = llvm.sub %c46, %i : i64
  %a = llvm.icmp "ult" %i, %c47 : i64
  llvm.cond_br %a, ^bb3, ^bb5
^bb3:
  %b = llvm.icmp "ult" %j, %c47 : i64
  llvm.cond_br %b, ^bb4, ^bb5
^bb4:
  %q = llvm.icmp "ult" %i, %n : i64
  llvm.cond_br %q, ^bb7, ^bb5
^bb7:
  %g = llvm.getelementptr %p[%j] : (!llvm.ptr, i64) -> !llvm.ptr, i64
  llvm.store %i, %g : i64, !llvm.ptr
  %i2 = llvm.add %i, %c1 : i64
  llvm.br ^bb1(%i2 : i64)
^bb5:
  llvm.return %c0 : i64
^bb6:
  llvm.return %i : i64
}
"#;
        let got = run(src);
        assert_eq!(got.matches("llvm.icmp").count(), 2, "{got}");
        assert!(got.contains(r#"llvm.icmp "ult" %"#) && !got.contains("47"), "{got}");
    }

    /// 递减的归纳变量：i 从 10 往下到 1，`i - 1 < 10` 折掉；初值未知时不折
    #[test]
    fn decreasing() {
        let src = r#"llvm.func @f(%p: !llvm.ptr, %m: i64) {
  %c0 = llvm.mlir.constant(0 : i64) : i64
  %c10 = llvm.mlir.constant(10 : i64) : i64
  %cm1 = llvm.mlir.constant(-1 : i64) : i64
  llvm.br ^bb1(%c10, %m : i64, i64)
^bb1(%i: i64, %k: i64):
  %z = llvm.icmp "eq" %i, %c0 : i64
  llvm.cond_br %z, ^bb4, ^bb2
^bb2:
  %d = llvm.add %i, %cm1 : i64
  %a = llvm.icmp "ult" %d, %c10 : i64
  %b = llvm.icmp "ult" %k, %c10 : i64
  %ab = llvm.and %a, %b : i1
  llvm.cond_br %ab, ^bb3, ^bb4
^bb3:
  %k2 = llvm.add %k, %cm1 : i64
  llvm.br ^bb1(%d, %k2 : i64, i64)
^bb4:
  llvm.return
}
"#;
        let got = run(src);
        assert_eq!(got.matches("llvm.icmp").count(), 2, "{got}");
    }
}
