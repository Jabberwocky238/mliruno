//! 按整数范围分析（[`IntRanges`]）改写的三个 pass（MLIR `IntRangeOptimizations.cpp`、`UnsignedWhenEquivalent.cpp`）：
//!
//! - `IntRangeOptimizations`（`-int-range-optimizations`）：范围只有一个值的整数结果 / 块参数换成常量（结果都换掉且
//!   op 可删时删 op）；被除数范围已在 `[0, 模)` 里的 `remui` / `remsi` 换成被除数。之后同上游的贪心驱动（不折叠、
//!   不化简区域、自底向上）合并、上提常量并删死 op。
//! - `IntRangeNarrowing`（`-arith-int-range-narrowing`）：操作数与结果的范围都装得下更窄的位宽时，把逐元素 op /
//!   `cmpi` 改在窄类型上算（前后插截断 / 扩展），`index_cast` 来回的链去掉。之后同上游的贪心驱动（折叠、自底向上）。
//! - `UnsignedWhenEquivalent`（`-arith-unsigned-when-equivalent`）：操作数与结果都不为负时，有符号的除、取余、
//!   最大最小、`extsi` 换成无符号的；操作数都不为负的有符号比较换成无符号比较。
//!
//! 可达性同上游（`DeadCodeAnalysis` + 常量传播）取 sccp 的结果。

use alloc::string::String;
use alloc::vec::Vec;

use functable::MultiThreadExecutor;
use mlircontext::{Attr, AttrData, IdSet, OpId, Traits, Ty, TypeData, ValueId, Context};
use mlirformat::{ApInt, Const, Scalar, Shaped};
use mlirformat::dialects::arith::{self, CmpIPredicate};
use mlircontext::{At, Mapping, StaticSingleAssignment};

use super::Canonicalize;
use crate::analysis::{IntRanges, Reach};
use crate::behaviors::{ConstantIntRanges, IntRangeTable};
use crate::behaviors::MemEffects;
use crate::{Behaviors, Pass, PassCx, PassError, RegionSimplify, Rewriter, RuleTable};

/// 可达性 + 范围
fn analyze(b: &Behaviors, table: &IntRangeTable, cx: PassCx<'_>, ssa: &StaticSingleAssignment<'_>, root: OpId) -> IntRanges {
    let reach = Reach::solve(cx.ctx(), &Behaviors::upstream(), ssa, root);
    IntRanges::solve(b, table, ssa, root, Some(&reach.live))
}

fn int_like(ctx: &Context, t: Ty) -> bool {
    matches!(ctx.ty_data(ctx.elem(t)), TypeData::Integer { .. } | &TypeData::Index)
}

/// 范围只有一个值时它的值
fn known_constant(ranges: &IntRanges, ssa: &StaticSingleAssignment<'_>, v: ValueId) -> Option<ApInt> {
    let ctx = ssa.ctx();
    let t = ssa.value(v).ty();
    if !int_like(ctx, t) || !ssa.value(v).has_uses() {
        return None;
    }
    let c = ranges.get(v)?.constant_value()?;
    (c.width == ConstantIntRanges::storage_width(ctx, t)).then_some(c)
}

/// 按范围优化
pub struct IntRangeOptimizations {
    behaviors: Behaviors,
    ranges: IntRangeTable,
}

impl IntRangeOptimizations {
    pub fn new() -> Self {
        Self { behaviors: Behaviors::upstream(), ranges: IntRangeTable::upstream() }
    }

    /// 范围推导表：外部方言在这里登记自己 op 的范围推导
    pub fn int_range_mut(&mut self) -> &mut IntRangeTable {
        &mut self.ranges
    }
}

impl Default for IntRangeOptimizations {
    fn default() -> Self {
        Self::new()
    }
}

impl Pass for IntRangeOptimizations {
    fn name(&self) -> &str {
        "int-range-optimizations"
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, op: OpId, exec: &MultiThreadExecutor) -> Result<(), PassError> {
        let mut ranges = analyze(&self.behaviors, &self.ranges, cx, ssa, op);
        let mut order = ssa.op(op).postorder();
        order.retain(|&o| o != op);
        order.reverse();
        let mut rw = Rewriter::new(ssa, cx.ctx(), cx.dialects(), &self.behaviors);
        for o in order {
            if !rw.ssa().op(o).exists() {
                continue;
            }
            if delete_trivial_rem(&mut rw, &ranges, o) {
                continue;
            }
            materialize_known(&mut rw, &mut ranges, o);
        }
        drop(rw);
        let mut driver = Canonicalize::new().fold(false).region_simplify(RegionSimplify::Disabled).top_down(false);
        *driver.rules_mut() = RuleTable::new();
        driver.run(cx, ssa, op, exec)
    }
}

/// 值换成常量（上游 `maybeReplaceWithConstant`）；常量按值所在方言物化，不行时用 arith
fn replace_with_constant(rw: &mut Rewriter<'_, '_>, ranges: &mut IntRanges, v: ValueId, at: At) -> bool {
    let ctx = rw.ctx();
    let Some(c) = known_constant(ranges, rw.ssa(), v) else { return false };
    let ssa = rw.ssa();
    let ty_id = ssa.value(v).ty();
    let ty = ssa.value(v).ty();
    let owner = ssa.value(v).defining_op().or_else(|| ssa.value(v).block().and_then(|b| ssa.block(b).parent_op()));
    let dialect = owner.map_or_else(|| String::from("arith"), |o| String::from(ssa.op(o).dialect()));
    let value = if Shaped::dims_of(ty, ctx).is_some() { Const::splat(Scalar::Int(c), ty.clone()).into_attr(ctx) } else { Const::scalar(Scalar::Int(c), ty.clone()).into_attr(ctx) };
    let fold = rw.behaviors().fold();
    let Some((name, st)) = fold.materialize(ssa, &dialect, value, ty_id).or_else(|| fold.materialize(ssa, "arith", value, ty_id)) else { return false };
    let k = rw.create_state(name, st, at);
    let n = rw.ssa().op(k).results()[0];
    ranges.remove(n);
    ranges.copy(v, n);
    rw.replace_all_uses(v, n);
    true
}

/// 上游 `MaterializeKnownConstantValues`
fn materialize_known(rw: &mut Rewriter<'_, '_>, ranges: &mut IntRanges, o: OpId) {
    let ssa = rw.ssa();
    if rw.ctx().has_trait(ssa.op(o).data(), Traits::CONSTANT_LIKE) {
        return;
    }
    let results = ssa.op(o).results().to_vec();
    let has_results = results.iter().any(|&v| known_constant(ranges, ssa, v).is_some());
    let region_args = ssa.op(o).regions().iter().any(|&r| ssa.region(r).blocks().iter().any(|&b| ssa.block(b).args().iter().any(|&a| known_constant(ranges, ssa, a).is_some())));
    if !has_results && !region_args {
        return;
    }
    let mut replaced_all = !results.is_empty();
    for &v in &results {
        let done = replace_with_constant(rw, ranges, v, At::Before(o));
        replaced_all &= done || !rw.ssa().value(v).has_uses();
    }
    if replaced_all && rw.dialects().trivially_dead(rw.ctx(), rw.ssa(), o) {
        for v in results {
            ranges.remove(v);
        }
        rw.erase(o);
        return;
    }
    let regions = rw.ssa().op(o).regions().to_vec();
    for r in regions {
        for b in rw.ssa().region(r).blocks().to_vec() {
            let at = rw.ssa().block(b).first_op().map_or(At::End(b), At::Before);
            for a in rw.ssa().block(b).args().to_vec() {
                replace_with_constant(rw, ranges, a, at);
            }
        }
    }
}

/// 上游 `DeleteTrivialRem`：模是正的常量、被除数的范围已在 `[0, 模)` 里
fn delete_trivial_rem(rw: &mut Rewriter<'_, '_>, ranges: &IntRanges, o: OpId) -> bool {
    let ctx = rw.ctx();
    let ssa = rw.ssa();
    let (lhs, rhs, unsigned) = if let Some(x) = ssa.op(o).get::<arith::RemUI>() {
        (x.lhs, x.rhs, true)
    } else if let Some(x) = ssa.op(o).get::<arith::RemSI>() {
        (x.lhs, x.rhs, false)
    } else {
        return false;
    };
    let Some(m) = rw.behaviors().fold().constant_attr(rw.ctx(), ssa, rhs).and_then(|a| ctx.attr_data(a).as_i64()) else { return false };
    if m <= 0 {
        return false;
    }
    let Some(r) = ranges.get(lhs) else { return false };
    let (min, max) = if unsigned { (r.umin, r.umax) } else { (r.smin, r.smax) };
    let below = |x: ApInt| !x.is_negative() && x.unsigned() < m as u128;
    if !below(min) || !below(max) || min.ucmp(max) == core::cmp::Ordering::Greater {
        return false;
    }
    rw.replace(o, &[lhs]);
    true
}

/// 截断 / 扩展的方式（上游 `CastKind`）
#[derive(Clone, Copy, PartialEq, Eq)]
enum CastKind {
    None,
    Signed,
    Unsigned,
    Both,
}

impl CastKind {
    /// 范围装得进 `w` 位时能用的方式（上游 `checkTruncatability`）
    fn of(r: &ConstantIntRanges, w: u32) -> Self {
        let src = r.smin.width;
        if src <= w {
            return Self::None;
        }
        let removed = src - w;
        let sign_bits = |x: ApInt| if x.is_negative() { x.not().count_leading_zeros() } else { x.count_leading_zeros() };
        let signed = sign_bits(r.smin) > removed && sign_bits(r.smax) > removed;
        let unsigned = r.umin.count_leading_zeros() >= removed && r.umax.count_leading_zeros() >= removed;
        match (signed, unsigned) {
            (true, true) => Self::Both,
            (true, false) => Self::Signed,
            (false, true) => Self::Unsigned,
            (false, false) => Self::None,
        }
    }

    fn merge(self, o: Self) -> Self {
        match (self, o) {
            (Self::None, _) | (_, Self::None) => Self::None,
            (Self::Both, x) | (x, Self::Both) => x,
            (a, b) if a == b => a,
            _ => Self::None,
        }
    }
}

/// 换成 `w` 位整数（形状不变）
fn narrow_type(ctx: &Context, t: Ty, w: u32) -> Ty {
    let e = TypeData::Integer { signedness: mlircontext::Signedness::Signless, width: w };
    if Shaped::dims_of(t, ctx).is_some() { Shaped::with_elem(t, ctx.ty(e), ctx) } else { ctx.ty(e) }
}

/// 插截断 / 扩展（上游 `doCast`）
fn do_cast(rw: &mut Rewriter<'_, '_>, src: ValueId, dst: Ty, kind: CastKind, at: At) -> ValueId {
    let ctx = rw.ctx();
    let st = rw.ssa().value(src).ty();
    if st == dst {
        return src;
    }
    let index = matches!(ctx.elem(st), Ty::INDEX) || matches!(ctx.elem(dst), Ty::INDEX);
    let o = if index {
        if kind == CastKind::Signed {
            rw.create_at(&arith::IndexCast { input: src, out: dst, ..Default::default() }, at)
        } else {
            rw.create_at(&arith::IndexCastUI { input: src, out: dst, ..Default::default() }, at)
        }
    } else if ConstantIntRanges::storage_width(ctx, dst) < ConstantIntRanges::storage_width(ctx, st) {
        rw.create_at(&arith::TruncI { input: src, out: dst, ..Default::default() }, at)
    } else if kind == CastKind::Signed {
        rw.create_at(&arith::ExtSI { input: src, out: dst, ..Default::default() }, at)
    } else {
        rw.create_at(&arith::ExtUI { input: src, out: dst, ..Default::default() }, at)
    };
    rw.ssa().op(o).results()[0]
}

/// 按范围把运算缩到更窄的位宽
pub struct IntRangeNarrowing {
    behaviors: Behaviors,
    ranges: IntRangeTable,
    widths: Vec<u32>,
}

impl IntRangeNarrowing {
    /// `widths`：目标支持的整数位宽（`int-bitwidths-supported`），按给出的先后试
    pub fn new(widths: Vec<u32>) -> Self {
        Self { behaviors: Behaviors::upstream(), ranges: IntRangeTable::upstream(), widths }
    }

    /// 范围推导表：外部方言在这里登记自己 op 的范围推导
    pub fn int_range_mut(&mut self) -> &mut IntRangeTable {
        &mut self.ranges
    }
}

impl Pass for IntRangeNarrowing {
    fn name(&self) -> &str {
        "arith-int-range-narrowing"
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, op: OpId, exec: &MultiThreadExecutor) -> Result<(), PassError> {
        let mut ranges = analyze(&self.behaviors, &self.ranges, cx, ssa, op);
        let mut order = ssa.op(op).postorder();
        order.retain(|&o| o != op);
        order.reverse();
        let mut rw = Rewriter::new(ssa, cx.ctx(), cx.dialects(), &self.behaviors);
        for o in order {
            if !rw.ssa().op(o).exists() {
                continue;
            }
            if !self.narrow_cmpi(&mut rw, &mut ranges, o) {
                self.narrow_elementwise(&mut rw, &mut ranges, o);
            }
        }
        // index_cast 来回的链（新插的也算），做到不动为止
        let mut changed = true;
        while changed {
            changed = false;
            let ops: Vec<OpId> = rw.ssa().op(op).preorder().collect();
            for o in ops {
                if rw.ssa().op(o).exists() && self.fold_index_cast_chain(&mut rw, o) {
                    changed = true;
                }
            }
        }
        drop(rw);
        let mut driver = Canonicalize::new().top_down(false);
        *driver.rules_mut() = RuleTable::new();
        driver.run(cx, ssa, op, exec)
    }
}

impl IntRangeNarrowing {
    fn collect(ranges: &IntRanges, vs: &[ValueId]) -> Option<Vec<ConstantIntRanges>> {
        vs.iter().map(|&v| ranges.get(v).copied()).collect()
    }

    /// 上游 `NarrowElementwise`
    fn narrow_elementwise(&self, rw: &mut Rewriter<'_, '_>, ranges: &mut IntRanges, o: OpId) -> bool {
        let ctx = rw.ctx();
        let ssa = rw.ssa();
        if !rw.ctx().has_trait(ssa.op(o).data(), Traits::ELEMENTWISE) {
            return false;
        }
        let results = ssa.op(o).results().to_vec();
        let operands = ssa.op(o).operands().to_vec();
        if results.is_empty() || operands.is_empty() {
            return false;
        }
        let (Some(mut rs), Some(res_rs)) = (Self::collect(ranges, &operands), Self::collect(ranges, &results)) else { return false };
        let n_operands = rs.len();
        rs.extend(res_rs);
        let src = ssa.value(results[0]).ty();
        if results.iter().any(|&r| ssa.value(r).ty() != src) || operands.iter().any(|&v| ssa.value(v).ty() != src) {
            return false;
        }
        let op = ssa.op(o);
        let signed_only = op.is::<arith::DivSI>() || op.is::<arith::CeilDivSI>() || op.is::<arith::FloorDivSI>() || op.is::<arith::RemSI>() || op.is::<arith::MaxSI>() || op.is::<arith::MinSI>() || op.is::<arith::ShRSI>();
        for &w in &self.widths {
            let mut kind = CastKind::Both;
            for r in &rs {
                kind = kind.merge(CastKind::of(r, w));
                if kind == CastKind::None {
                    break;
                }
            }
            kind = kind.merge(if signed_only { CastKind::Signed } else { CastKind::Both });
            if kind == CastKind::None {
                continue;
            }
            let target = narrow_type(ctx, src, w);
            if target == src {
                continue;
            }
            let at = At::Before(o);
            let mut map = Mapping::new();
            for (&a, r) in operands.iter().zip(&rs[..n_operands]) {
                let k = if kind == CastKind::Signed && r.is_known_nonneg() { CastKind::Both } else { kind };
                let n = do_cast(rw, a, target, k, at);
                map.map_value(a, n);
            }
            let new = rw.clone(o, &mut map, at);
            for r in rw.ssa().op(new).results().to_vec() {
                let h_ty = target;
                rw.set_result_type(new, r, h_ty);
            }
            let mut outs = Vec::new();
            for (n, &old) in rw.ssa().op(new).results().to_vec().into_iter().zip(&results) {
                let back = do_cast(rw, n, src, kind, at);
                ranges.copy(old, back);
                outs.push(back);
            }
            rw.replace(o, &outs);
            return true;
        }
        false
    }

    /// 上游 `NarrowCmpI`
    fn narrow_cmpi(&self, rw: &mut Rewriter<'_, '_>, ranges: &mut IntRanges, o: OpId) -> bool {
        let ctx = rw.ctx();
        let Some(x) = rw.ssa().op(o).get::<arith::CmpI>() else { return false };
        let Some(rs) = Self::collect(ranges, &[x.lhs, x.rhs]) else { return false };
        let signed = matches!(x.predicate, CmpIPredicate::sge | CmpIPredicate::sgt | CmpIPredicate::sle | CmpIPredicate::slt);
        let src = rw.ssa().value(x.lhs).ty();
        for &w in &self.widths {
            let (lk, rk) = (CastKind::of(&rs[0], w), CastKind::of(&rs[1], w));
            let kind = lk.merge(rk).merge(if signed { CastKind::Signed } else { CastKind::Both });
            if kind == CastKind::None {
                continue;
            }
            let target = narrow_type(ctx, src, w);
            if target == src {
                continue;
            }
            let at = At::Before(o);
            let l = do_cast(rw, x.lhs, target, lk, at);
            let r = do_cast(rw, x.rhs, target, rk, at);
            let mut map = Mapping::new();
            map.map_value(x.lhs, l);
            map.map_value(x.rhs, r);
            let new = rw.clone(o, &mut map, at);
            let nr = rw.ssa().op(new).results()[0];
            ranges.copy(rw.ssa().op(o).results()[0], nr);
            rw.replace(o, &[nr]);
            return true;
        }
        false
    }

    /// 上游 `FoldIndexCastChain`：`index_cast(index_cast(x : iN → index) : index → iN)` → `x`（`N` 是支持的位宽）
    fn fold_index_cast_chain(&self, rw: &mut Rewriter<'_, '_>, o: OpId) -> bool {
        let ctx = rw.ctx();
        let ssa = rw.ssa();
        let (input, out, src) = if let Some(x) = ssa.op(o).get::<arith::IndexCast>() {
            let Some(s) = ssa.value(x.input).defining::<arith::IndexCast>() else { return false };
            (x.input, x.out, s.input)
        } else if let Some(x) = ssa.op(o).get::<arith::IndexCastUI>() {
            let Some(s) = ssa.value(x.input).defining::<arith::IndexCastUI>() else { return false };
            (x.input, x.out, s.input)
        } else {
            return false;
        };
        let out = out;
        if ssa.value(src).ty() != out || !matches!(ssa.value(input).ty(), Ty::INDEX) {
            return false;
        }
        let TypeData::Integer { width, .. } = ctx.ty_data(out) else { return false };
        if !self.widths.contains(&width) {
            return false;
        }
        rw.replace(o, &[src]);
        true
    }
}

/// 能证明等价时把有符号运算换成无符号的
pub struct UnsignedWhenEquivalent {
    behaviors: Behaviors,
    ranges: IntRangeTable,
}

impl UnsignedWhenEquivalent {
    pub fn new() -> Self {
        Self { behaviors: Behaviors::upstream(), ranges: IntRangeTable::upstream() }
    }

    /// 范围推导表：外部方言在这里登记自己 op 的范围推导
    pub fn int_range_mut(&mut self) -> &mut IntRangeTable {
        &mut self.ranges
    }
}

impl Default for UnsignedWhenEquivalent {
    fn default() -> Self {
        Self::new()
    }
}

impl Pass for UnsignedWhenEquivalent {
    fn name(&self) -> &str {
        "arith-unsigned-when-equivalent"
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, op: OpId, _exec: &MultiThreadExecutor) -> Result<(), PassError> {
        let ranges = analyze(&self.behaviors, &self.ranges, cx, ssa, op);
        let ops: Vec<OpId> = ssa.op(op).postorder().into_iter().filter(|&o| o != op).collect();
        let mut rw = Rewriter::new(ssa, cx.ctx(), cx.dialects(), &self.behaviors);
        let mut seen: IdSet<OpId> = IdSet::default();
        for o in ops {
            if !rw.ssa().op(o).exists() || !seen.insert(o) {
                continue;
            }
            to_unsigned(&mut rw, &ranges, o);
        }
        Ok(())
    }
}

/// 值的范围已知且不为负（上游 `staticallyNonNegative`）
fn nonneg(ranges: &IntRanges, v: ValueId) -> bool {
    ranges.get(v).is_some_and(ConstantIntRanges::is_known_nonneg)
}

fn to_unsigned(rw: &mut Rewriter<'_, '_>, ranges: &IntRanges, o: OpId) -> bool {
    let ssa = rw.ssa();
    if let Some(x) = ssa.op(o).get::<arith::CmpI>() {
        let p = match x.predicate {
            CmpIPredicate::sle => CmpIPredicate::ule,
            CmpIPredicate::slt => CmpIPredicate::ult,
            CmpIPredicate::sge => CmpIPredicate::uge,
            CmpIPredicate::sgt => CmpIPredicate::ugt,
            _ => return false,
        };
        if !(nonneg(ranges, x.lhs) && nonneg(ranges, x.rhs)) {
            return false;
        }
        return rw.replace_with(o, &arith::CmpI { predicate: p, lhs: x.lhs, rhs: x.rhs, result: x.result, ..Default::default() });
    }
    let op = ssa.op(o);
    if !op.operands().iter().chain(op.results()).all(|&v| nonneg(ranges, v)) {
        return false;
    }
    if let Some(x) = op.get::<arith::DivSI>() {
        rw.replace_with(o, &arith::DivUI { lhs: x.lhs, rhs: x.rhs, is_exact: x.is_exact, result: x.result, ..Default::default() })
    } else if let Some(x) = op.get::<arith::CeilDivSI>() {
        rw.replace_with(o, &arith::CeilDivUI { lhs: x.lhs, rhs: x.rhs, result: x.result, ..Default::default() })
    } else if let Some(x) = op.get::<arith::FloorDivSI>() {
        rw.replace_with(o, &arith::DivUI { lhs: x.lhs, rhs: x.rhs, result: x.result, ..Default::default() })
    } else if let Some(x) = op.get::<arith::RemSI>() {
        rw.replace_with(o, &arith::RemUI { lhs: x.lhs, rhs: x.rhs, result: x.result, ..Default::default() })
    } else if let Some(x) = op.get::<arith::MinSI>() {
        rw.replace_with(o, &arith::MinUI { lhs: x.lhs, rhs: x.rhs, result: x.result, ..Default::default() })
    } else if let Some(x) = op.get::<arith::MaxSI>() {
        rw.replace_with(o, &arith::MaxUI { lhs: x.lhs, rhs: x.rhs, result: x.result, ..Default::default() })
    } else if let Some(x) = op.get::<arith::ExtSI>() {
        rw.replace_with(o, &arith::ExtUI { input: x.input, out: x.out, ..Default::default() })
    } else {
        false
    }
}
