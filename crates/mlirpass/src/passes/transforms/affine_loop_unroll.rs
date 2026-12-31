//! `AffineLoopUnroll`（`affine-loop-unroll`）：展开最内层的 `affine.for`（上游 `LoopUnroll.cpp` 与 `LoopUtils.cpp` 的
//! `loopUnrollByFactor` / `loopUnrollFull` / `loopUnrollUpToFactor` / `promoteIfSingleIteration`）。
//!
//! - 选项：`unroll-factor`（缺省 4，-1 为完全展开）、`unroll-up-to-factor`、`unroll-num-reps`（缺省 1）、
//!   `unroll-full-threshold`（给了且完全展开时，只完全展开静态迭代次数不超过它的循环，不限于最内层）、`cleanup-unroll`。
//! - 按因子展开：步长乘因子，循环体复制因子 - 1 份接在原体后面（第 i 份的归纳变量为 `iv + i * step`，迭代参数接上一份
//!   yield 的值）。迭代次数不一定被因子整除时，另建一个接尾的清理循环（`cleanup-unroll` 时改为完全展开）。
//! - 只迭代一次的循环把循环体提到外面。

use alloc::vec::Vec;

use functable::Executor;
use mlircontext::{Attr, AttrData, BlockId, OpId, Ty, ValueId, AttrTrait};
use mlirformat::{AffineExpr, AffineMap};
use mlirformat::dialects::{affine, func};
use mlircontext::{At, Mapping, StaticSingleAssignment};

use crate::passes::affine_apply::{AffineForLoop, MapComposer};
use crate::{Pass, PassRewriter, PassError};

/// `affine-loop-unroll`
pub struct AffineLoopUnroll {
    factor: i64,
    up_to_factor: bool,
    reps: u32,
    full_threshold: Option<u64>,
    cleanup: bool,
}

impl Default for AffineLoopUnroll {
    fn default() -> Self {
        Self::new()
    }
}

impl AffineLoopUnroll {
    pub fn new() -> Self {
        Self { factor: 4, up_to_factor: false, reps: 1, full_threshold: None, cleanup: false }
    }

    /// 选项 `unroll-factor`（-1 为完全展开）
    pub fn factor(mut self, f: i64) -> Self {
        self.factor = f;
        self
    }

    /// 选项 `unroll-up-to-factor`
    pub fn up_to_factor(mut self, on: bool) -> Self {
        self.up_to_factor = on;
        self
    }

    /// 选项 `unroll-num-reps`
    pub fn reps(mut self, n: u32) -> Self {
        self.reps = n;
        self
    }

    /// 选项 `unroll-full-threshold`
    pub fn full_threshold(mut self, n: u64) -> Self {
        self.full_threshold = Some(n);
        self
    }

    /// 选项 `cleanup-unroll`
    pub fn cleanup(mut self, on: bool) -> Self {
        self.cleanup = on;
        self
    }

    /// 上游 `runOnAffineForOp`
    fn unroll_one(&self, rw: &mut PassRewriter<'_, '_>, lp: OpId) -> bool {
        if self.factor == -1 {
            return full(rw, lp);
        }
        if self.up_to_factor {
            return up_to_factor(rw, lp, self.factor as u64);
        }
        by_factor(rw, lp, self.factor as u64, self.cleanup)
    }
}

impl<E: Executor + Sync> Pass<E> for AffineLoopUnroll {
    fn name(&self) -> &str {
        "affine-loop-unroll"
    }

    fn run(&self, _: &E, rw: &mut PassRewriter<'_, '_>, root: OpId) -> Result<(), PassError> {
        if !(self.factor > 0 || self.factor == -1) {
            return Err(PassError::new(Pass::<E>::name(self), "Invalid option: 'unroll-factor' should be greater than 0 or equal to -1"));
        }
        if let (-1, Some(th)) = (self.factor, self.full_threshold) {
            let ssa = rw.ssa();
            let loops: Vec<OpId> = ssa.op(root).postorder().into_iter().filter(|&o| ssa.op(o).is::<affine::ForOp>()).filter(|&o| trip_count(rw, o).is_some_and(|t| t <= th)).collect();
            for lp in loops {
                full(rw, lp);
            }
            return Ok(());
        }
        for _ in 0..self.reps {
            let loops: Vec<OpId> = rw.ssa().op(root).postorder().into_iter().filter(|&o| rw.ssa().op(o).is::<affine::ForOp>() && innermost(rw.ssa(), o)).collect();
            if loops.is_empty() {
                break;
            }
            let mut unrolled = false;
            for lp in loops {
                unrolled |= self.unroll_one(rw, lp);
            }
            if !unrolled {
                break;
            }
        }
        Ok(())
    }
}

/// 循环体里没有别的 `affine.for`
fn innermost(ssa: &StaticSingleAssignment<'_>, lp: OpId) -> bool {
    !ssa.op(lp).preorder().skip(1).any(|o| ssa.op(o).is::<affine::ForOp>())
}

/// 上游 `promoteIfSingleIteration`：只迭代一次的循环换成循环体
pub(super) fn promote_if_single_iteration(rw: &mut PassRewriter<'_, '_>, lp: OpId) -> bool {
    let ctx = rw.ctx();
    let Some(f) = rw.ssa().op(lp).get::<affine::ForOp>() else { return false };
    let composer = MapComposer::new(rw.ctx(), rw.dialects(), rw.ssa(), rw.behaviors());
    if AffineForLoop::new(composer, f.clone()).static_trip_count(ctx) != Some(1) {
        return false;
    }
    let Some(lb) = AffineMap::of(f.lower_bound_map, ctx) else { return false };
    if lb.results.len() != 1 {
        return false;
    }
    let Some(&body) = rw.ssa().region(f.region).blocks().first() else { return false };
    let args = rw.ssa().block(body).args().to_vec();
    let iv = args[0];
    if rw.ssa().value(iv).has_uses() {
        let new = if let Some(c) = lb.single_constant() {
            // 常量放到所在函数的开头
            let func = rw.ssa().op(lp).ancestors().find(|&a| rw.ssa().op(a).is::<func::FuncOp>());
            let at = match func.and_then(|f| rw.ssa().op(f).regions().first().copied()).and_then(|r| rw.ssa().region(r).blocks().first().copied()) {
                Some(b) => At::Start(b),
                None => At::Before(lp),
            };
            rw.index_const(ctx, c, at)
        } else if lb.is_identity() && lb.dims == 1 {
            f.lower_bound_operands[0]
        } else {
            let apply = affine::ApplyOp { map: f.lower_bound_map, map_operands: f.lower_bound_operands.clone(), result: Ty::INDEX, ..Default::default() };
            rw.new_value(&apply, At::Before(lp))
        };
        rw.replace_all_uses(iv, new);
    }
    // 迭代参数换成初值，结果换成 yield 的值
    for (&a, &init) in args[1..].iter().zip(&f.inits) {
        rw.replace_all_uses(a, init);
    }
    let ops: Vec<OpId> = rw.ssa().block(body).ops().collect();
    let (&yield_op, rest) = ops.split_last().expect("循环体有 yield");
    let yielded = rw.ssa().op(yield_op).operands().to_vec();
    for (&r, &y) in rw.ssa().op(lp).results().to_vec().iter().zip(&yielded) {
        rw.replace_all_uses(r, y);
    }
    for &o in rest {
        rw.move_to(o, At::Before(lp));
    }
    rw.erase(lp);
    true
}

fn trip_count(rw: &PassRewriter<'_, '_>, lp: OpId) -> Option<u64> {
    let ssa = rw.ssa();
    let ctx = rw.ctx();
    let f = ssa.op(lp).get::<affine::ForOp>()?;
    AffineForLoop::new(MapComposer::new(rw.ctx(), rw.dialects(), ssa, rw.behaviors()), f).static_trip_count(ctx)
}

/// 上游 `getTripCountMapAndOperands`：迭代次数的映射（上界多结果时每个一项）与操作数
fn trip_count_map(rw: &PassRewriter<'_, '_>, f: &affine::ForOp) -> Option<(AffineMap, Vec<ValueId>)> {
    let ctx = rw.ctx();
    let step = f.step_value(ctx);
    let lb = AffineMap::of(f.lower_bound_map, ctx)?;
    let ub = AffineMap::of(f.upper_bound_map, ctx)?;
    if let (Some(l), Some(u)) = (lb.single_constant(), ub.single_constant()) {
        let span = (u - l).max(0);
        return Some((AffineMap::constant((span + step - 1).div_euclid(step)), Vec::new()));
    }
    let [lb_expr] = &lb.results[..] else { return None };
    let splat = AffineMap { dims: lb.dims, syms: lb.syms, results: alloc::vec![lb_expr.clone(); ub.results.len()] };
    let composer = MapComposer::new(rw.ctx(), rw.dialects(), rw.ssa(), rw.behaviors());
    let (diff, ops) = composer.difference(ctx, (&ub, &f.upper_bound_operands), (&splat, &f.lower_bound_operands));
    let results = diff.results.iter().map(|r| r.clone().ceil_div(AffineExpr::Const(step))).collect();
    Some((AffineMap { dims: diff.dims, syms: diff.syms, results }, ops))
}

/// 上游 `getLargestDivisorOfTripCount`
fn largest_divisor(rw: &PassRewriter<'_, '_>, f: &affine::ForOp) -> u64 {
    let Some((map, _)) = trip_count_map(rw, f) else { return 1 };
    let mut gcd: Option<u64> = None;
    for r in &map.results {
        let this = match r {
            AffineExpr::Const(0) => u64::MAX,
            AffineExpr::Const(c) => *c as u64,
            e => e.largest_known_divisor() as u64,
        };
        gcd = Some(gcd.map_or(this, |g| AffineExpr::gcd(g, this)));
    }
    gcd.unwrap_or(1)
}

/// 上游 `loopUnrollFull`
fn full(rw: &mut PassRewriter<'_, '_>, lp: OpId) -> bool {
    match trip_count(rw, lp) {
        Some(0) => true,
        Some(1) => promote_if_single_iteration(rw, lp),
        Some(n) => by_factor(rw, lp, n, false),
        None => false,
    }
}

/// 上游 `loopUnrollUpToFactor`
fn up_to_factor(rw: &mut PassRewriter<'_, '_>, lp: OpId, factor: u64) -> bool {
    match trip_count(rw, lp) {
        Some(n) if n < factor => by_factor(rw, lp, n, false),
        _ => by_factor(rw, lp, factor, false),
    }
}

/// 上游 `loopUnrollByFactor`
fn by_factor(rw: &mut PassRewriter<'_, '_>, lp: OpId, factor: u64, cleanup_unroll: bool) -> bool {
    let ctx = rw.ctx();
    let Some(f) = rw.ssa().op(lp).get::<affine::ForOp>() else { return false };
    let trip = trip_count(rw, lp);
    if factor == 1 {
        return trip != Some(1) || promote_if_single_iteration(rw, lp);
    }
    let Some(&body) = rw.ssa().region(f.region).blocks().first() else { return false };
    let ops: Vec<OpId> = rw.ssa().block(body).ops().collect();
    if ops.len() == 1 {
        return true;
    }
    if let Some(t) = trip {
        if t < factor {
            return cleanup_unroll && full(rw, lp);
        }
    }
    if !largest_divisor(rw, &f).is_multiple_of(factor) {
        let single = |a: Attr| AffineMap::of(a, ctx).is_some_and(|m| m.results.len() == 1);
        if !single(f.lower_bound_map) || !single(f.upper_bound_map) {
            return false;
        }
        if cleanup_unroll {
            return full(rw, lp);
        }
        if !cleanup_loop(rw, lp, factor) {
            return false;
        }
    }
    let Some(mut f) = rw.ssa().op(lp).get::<affine::ForOp>() else { return false };
    let step = f.step_value(ctx);
    f.step = ctx.attr(AttrData::int((step * factor as i64) as i128, Some(Ty::INDEX)));
    assert!(rw.update(lp, &f), "同一个 affine.for");
    generate(rw, body, factor, step);
    promote_if_single_iteration(rw, lp);
    true
}

/// 上游 `generateUnrolledLoop`：循环体复制 `factor - 1` 份接在 yield 前
fn generate(rw: &mut PassRewriter<'_, '_>, body: BlockId, factor: u64, step: i64) {
    let ctx = rw.ctx();
    let ops: Vec<OpId> = rw.ssa().block(body).ops().collect();
    let (&yield_op, originals) = ops.split_last().expect("循环体有 yield");
    let args = rw.ssa().block(body).args().to_vec();
    let (iv, iter_args) = (args[0], &args[1..]);
    let yielded = rw.ssa().op(yield_op).operands().to_vec();
    let mut last = yielded.clone();
    for i in 1..factor {
        let mut map = Mapping::new();
        for (&a, &v) in iter_args.iter().zip(&last) {
            map.map_value(a, v);
        }
        if rw.ssa().value(iv).has_uses() {
            let bump = AffineMap { dims: 1, syms: 0, results: alloc::vec![AffineExpr::Dim(0).add_const(i as i64 * step)] };
            let apply = affine::ApplyOp { map: bump.attr(ctx), map_operands: alloc::vec![iv], result: Ty::INDEX, ..Default::default() };
            let v = rw.new_value(&apply, At::Before(yield_op));
            map.map_value(iv, v);
        }
        for &o in originals {
            rw.clone(o, &mut map, At::Before(yield_op));
        }
        for (k, &y) in yielded.iter().enumerate() {
            if rw.ssa().value(y).defining_op().is_some_and(|d| rw.ssa().op(d).parent_block() == Some(body)) {
                last[k] = map.value(y);
            }
        }
    }
    for (k, &v) in last.iter().enumerate() {
        rw.set_operand(yield_op, k, v);
    }
}

/// 上游 `generateCleanupLoopForUnroll`：复制一个接尾的清理循环，主循环上界与它的下界都设成
/// `lb + tc - tc mod factor`（乘步长）
fn cleanup_loop(rw: &mut PassRewriter<'_, '_>, lp: OpId, factor: u64) -> bool {
    let ctx = rw.ctx();
    let Some(f) = rw.ssa().op(lp).get::<affine::ForOp>() else { return false };
    let Some((tc, tc_ops)) = trip_count_map(rw, &f) else { return false };
    let step = f.step_value(ctx);
    // 上游 `getCleanupLoopLowerBound`：先建 lb 与各项 bump 的 affine.apply，再整体合成、化简
    let lb = rw.new_value(&affine::ApplyOp { map: f.lower_bound_map, map_operands: f.lower_bound_operands, result: Ty::INDEX, ..Default::default() }, At::Before(lp));
    let mut operands = alloc::vec![lb];
    let mut results = Vec::new();
    for (i, e) in tc.results.iter().enumerate() {
        let bump = e.clone().sub(e.clone().modulo(AffineExpr::Const(factor as i64))).mul_const(step);
        let m = AffineMap { dims: tc.dims, syms: tc.syms, results: alloc::vec![bump] };
        operands.push(rw.new_value(&affine::ApplyOp { map: m.attr(ctx), map_operands: tc_ops.clone(), result: Ty::INDEX, ..Default::default() }, At::Before(lp)));
        results.push(AffineExpr::Dim(0).add(AffineExpr::Dim(i as u32 + 1)));
    }
    let created = operands.clone();
    let mut map = AffineMap { dims: 1 + tc.results.len() as u32, syms: 0, results };
    let composer = MapComposer::new(rw.ctx(), rw.dialects(), rw.ssa(), rw.behaviors());
    composer.fully_compose(ctx, &mut map, &mut operands);
    map = map.simplified();
    composer.canonicalize(ctx, &mut map, &mut operands);
    for v in created {
        if !rw.ssa().value(v).has_uses() {
            let d = rw.ssa().value(v).defining_op().expect("apply 的结果");
            rw.erase(d);
        }
    }
    // 清理循环：原循环的克隆，放在后面，接上原循环的结果
    let c = rw.clone(lp, &mut Mapping::new(), At::After(lp));
    let results = rw.ssa().op(lp).results().to_vec();
    let cresults = rw.ssa().op(c).results().to_vec();
    for (&r, &cr) in results.iter().zip(&cresults) {
        rw.replace_all_uses(r, cr);
    }
    let Some(mut cf) = rw.ssa().op(c).get::<affine::ForOp>() else { return false };
    cf.inits = results;
    cf.lower_bound_map = map.attr(ctx);
    cf.lower_bound_operands = operands.clone();
    assert!(rw.update(c, &cf), "同一个 affine.for");
    promote_if_single_iteration(rw, c);
    let Some(mut nf) = rw.ssa().op(lp).get::<affine::ForOp>() else { return false };
    nf.upper_bound_map = map.attr(ctx);
    nf.upper_bound_operands = operands;
    assert!(rw.update(lp, &nf), "同一个 affine.for");
    true
}
