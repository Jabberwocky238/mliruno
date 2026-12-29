//! scf 方言的 region 分支（MLIR `SCF.cpp` 里各 op 的 `getSuccessorRegions` 等）

use mlirformat::dialects::arith::IntegerOverflowFlags;
use alloc::borrow::Cow;
use smallvec::smallvec;
use core::ops::Range;

use mlircontext::{Attr, AttrData, OpId, Ty, TypeData, ValueId, Context};
use mlirformat::{Const, Shaped, ApInt};
use mlircontext::StaticSingleAssignment;
use mlirformat::dialects::{arith, scf};

use super::{BranchCx, Point, RegionBranch, RegionTerminator, Successor, Successors};

/// 常量 `i1` 的值（`BoolAttr`）
fn bool_const(ctx: &Context, a: Option<Cow<'_, Attr>>) -> Option<bool> {
    let k = Const::of(ctx, a?)?;
    if k.elements || Shaped::int_width_of(k.ty, ctx)?.0 != 1 {
        return None;
    }
    Some(!k.values[0].int()?.is_zero())
}

/// 循环界：SSA 值，或静态写在属性里的 `index`（MLIR 的 `OpFoldResult`）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Bound {
    Value(ValueId),
    Index(i64)}

/// `scf.for` 的静态迭代次数
pub(crate) fn static_trip_count(cx: &BranchCx<'_, '_>, f: &scf::For) -> Option<u128> {
    let konst = |v: ValueId| cx.constant(v);
    trip_count(cx.ssa(), &konst, Bound::Value(f.lower_bound), Bound::Value(f.upper_bound), Bound::Value(f.step), !f.unsigned_cmp)
}

/// 静态迭代次数（MLIR 的 `constantTripCount`，带 `computeUbMinusLb`）；`konst` 给出常量值
pub(crate) fn trip_count<'c, 'a>(ssa: &StaticSingleAssignment<'_>, konst: &dyn Fn(ValueId) -> Option<Cow<'c, Attr>>, lb: Bound, ub: Bound, step: Bound, signed: bool) -> Option<u128> {
    let ctx = ssa.ctx();
    // 位宽与是否 index：静态界是 index
    let kind = |b: Bound| match b {
        Bound::Index(_) => (64, true),
        Bound::Value(v) => match ssa.value(v).ty() {
            Ty::INDEX => (64, true),
            t => (Shaped::int_width_of(t, ctx).map_or(64, |x| x.0), false)}};
    if kind(lb) != kind(ub) {
        return None;
    }
    let w = kind(lb).0;
    let mask = if w >= 128 { u128::MAX } else { (1u128 << w) - 1 };
    let sext = |x: u128| -> i128 { if w >= 128 { x as i128 } else { ((x << (128 - w)) as i128) >> (128 - w) } };
    let int = |b: Bound| match b {
        Bound::Index(i) => Some(i as u128 & mask),
        Bound::Value(v) => {
            let a = konst(v)?;
            // 整数字面量直接解析，不做出 `Const`（不分配）
            if let x @ AttrData::Int { ty: Some(ty), .. } = ctx.attr_data(*a) {
                Shaped::int_width_of(ctx.elem(*ty), ctx)?;
                return Some(ApInt::of_attr(ctx, *x, ty)?.unsigned() & mask);
            }
            let k = Const::of(ctx, a)?;
            Shaped::int_width_of(ctx.elem(k.ty), ctx)?;
            Some(k.values.first()?.int()?.unsigned() & mask)
        }
    };
    if lb == ub {
        return Some(0);
    }
    // 每个界的常量只取一次
    let lb_c = int(lb);
    if lb_c == Some(0) && ub == step {
        return Some(1);
    }
    let step_c = int(step);
    if step_c == Some(0) {
        return None;
    }
    let ub_c = int(ub);
    let diff = if let Some(l) = lb_c {
        let u = ub_c?;
        if if signed { sext(u) <= sext(l) } else { u <= l } {
            return Some(0);
        }
        u.wrapping_sub(l) & mask
    } else {
        if ub_c.is_some() {
            return None;
        }
        let (Bound::Value(lb), Bound::Value(ub)) = (lb, ub) else { return None };
        // ub = addi lb, c（带 nsw / nuw）
        let add = ssa.value(ub).defining_op().and_then(|d| ssa.op(d).get::<arith::AddI>())?;
        if !add.overflow_flags.contains(if signed { IntegerOverflowFlags::nsw } else { IntegerOverflowFlags::nuw }) || add.lhs != lb {
            return None;
        }
        let k = Const::of(ctx, konst(add.rhs)?)?;
        let d = k.values.first()?.int()?;
        let dw = d.width;
        let dm = if dw >= 128 { u128::MAX } else { (1u128 << dw) - 1 };
        let dv = d.unsigned() & dm;
        if signed && dw > 0 && (dv >> (dw - 1)) & 1 == 1 {
            return Some(0);
        }
        dv
    };
    let s = step_c?;
    if signed && (s >> (w - 1)) & 1 == 1 {
        return None;
    }
    Some(diff.div_ceil(s))
}

impl<'a> RegionBranch<'a> for scf::For {
    fn successors(&self, cx: &BranchCx<'_, 'a>, _: OpId, from: Point) -> Successors {
        if let Some(n) = static_trip_count(cx, self) {
            match from {
                Point::Parent => return smallvec![if n == 0 { Successor::Parent } else { Successor::Region(0) }],
                Point::Terminator(_) if n == 1 => return smallvec![Successor::Parent],
                _ => {}
            }
        }
        smallvec![Successor::Region(0), Successor::Parent]
    }

    fn entry_operands(&self, _: Successor) -> Range<usize> {
        3..3 + self.init_args.len()
    }

    fn inputs(&self, ssa: &StaticSingleAssignment<'_>, op: OpId, to: Successor) -> Range<usize> {
        match to {
            Successor::Region(_) => 1..ssa.op(op).regions().first().and_then(|&r| ssa.region(r).blocks().first()).map_or(1, |&b| ssa.block(b).args().len()),
            Successor::Parent => 0..ssa.op(op).results().len()}
    }

    /// 归纳变量换成下界
    fn non_input_replacement(&self, ssa: &StaticSingleAssignment<'_>, op: OpId, v: ValueId) -> Option<ValueId> {
        let body = *ssa.region(*ssa.op(op).regions().first()?).blocks().first()?;
        (ssa.block(body).args().first() == Some(&v)).then_some(self.lower_bound)
    }
}

impl<'a> RegionBranch<'a> for scf::If {
    fn regions_at_most_once(&self) -> bool {
        true
    }

    fn successors(&self, cx: &BranchCx<'_, 'a>, _: OpId, from: Point) -> Successors {
        let ctx = cx.ssa().ctx();
        if let Point::Terminator(_) = from {
            return smallvec![Successor::Parent];
        }
        let else_empty = cx.ssa().region(self.else_region).blocks().is_empty();
        let c = bool_const(ctx, cx.operand_constant(self.condition));
        let mut out = Successors::new();
        if c != Some(false) {
            out.push(Successor::Region(0));
        }
        if c != Some(true) {
            out.push(if else_empty { Successor::Parent } else { Successor::Region(1) });
        }
        out
    }

    fn inputs(&self, ssa: &StaticSingleAssignment<'_>, op: OpId, to: Successor) -> Range<usize> {
        match to {
            Successor::Region(_) => 0..0,
            Successor::Parent => 0..ssa.op(op).results().len()}
    }
}

impl<'a> RegionBranch<'a> for scf::While {
    fn successors(&self, cx: &BranchCx<'_, 'a>, _: OpId, from: Point) -> Successors {
        let ctx = cx.ssa().ctx();
        let ssa = cx.ssa();
        let Point::Terminator(t) = from else { return smallvec![Successor::Region(0)] };
        // after 里的 yield 回到 before
        if ssa.op(t).parent_block().and_then(|b| ssa.block(b).parent()) == Some(self.after) {
            return smallvec![Successor::Region(0)];
        }
        // before 里的 scf.condition：可按操作数常量时用它自己的 getSuccessorRegions（after、op），
        // 否则用 WhileOp::getSuccessorRegions（op、after）
        if let Some(c) = bool_const(ctx, cx.operand_constant(ssa.op(t).operands()[0])) {
            return smallvec![if c { Successor::Region(1) } else { Successor::Parent }];
        }
        if cx.operand_consts {
            smallvec![Successor::Region(1), Successor::Parent]
        } else {
            smallvec![Successor::Parent, Successor::Region(1)]
        }
    }

    fn entry_operands(&self, _: Successor) -> Range<usize> {
        0..self.inits.len()
    }

    fn inputs(&self, ssa: &StaticSingleAssignment<'_>, op: OpId, to: Successor) -> Range<usize> {
        let args = |r| ssa.region(r).blocks().first().map_or(0, |&b| ssa.block(b).args().len());
        match to {
            Successor::Region(0) => 0..args(self.before),
            Successor::Region(_) => 0..args(self.after),
            Successor::Parent => 0..ssa.op(op).results().len()}
    }
}

impl<'a> RegionBranch<'a> for scf::ExecuteRegion {
    fn successors(&self, _: &BranchCx<'_, 'a>, _: OpId, from: Point) -> Successors {
        match from {
            Point::Parent => smallvec![Successor::Region(0)],
            Point::Terminator(_) => smallvec![Successor::Parent]}
    }

    fn inputs(&self, ssa: &StaticSingleAssignment<'_>, op: OpId, to: Successor) -> Range<usize> {
        match to {
            Successor::Region(_) => 0..0,
            Successor::Parent => 0..ssa.op(op).results().len()}
    }

    fn inlinable(&self) -> bool {
        !self.no_inline
    }
}

impl<'a> RegionBranch<'a> for scf::IndexSwitch {
    fn regions_at_most_once(&self) -> bool {
        true
    }

    fn successors(&self, cx: &BranchCx<'_, 'a>, op: OpId, from: Point) -> Successors {
        let ctx = cx.ssa().ctx();
        if let Point::Terminator(_) = from {
            return smallvec![Successor::Parent];
        }
        let all = || (0..cx.ssa().op(op).regions().len()).map(Successor::Region).collect();
        let Some(k) = cx.operand_constant(self.arg).and_then(|a| Const::of(ctx, a)) else {
            return all();
        };
        let Some(v) = k.values.first().and_then(|s| s.int()) else { return all() };
        let cases = Const::ints_of(ctx, self.cases).unwrap_or_default();
        match cases.iter().position(|&c| i128::from(c) == v.signed()) {
            Some(i) => smallvec![Successor::Region(1 + i)],
            None => smallvec![Successor::Region(0)]}
    }

    fn inputs(&self, ssa: &StaticSingleAssignment<'_>, op: OpId, to: Successor) -> Range<usize> {
        match to {
            Successor::Region(_) => 0..0,
            Successor::Parent => 0..ssa.op(op).results().len()}
    }
}

impl<'a> RegionTerminator<'a> for scf::YieldOp {
    fn successor_operands(&self, _: Successor) -> Range<usize> {
        0..self.results.len()
    }
}

impl<'a> RegionTerminator<'a> for scf::ConditionOp {
    fn successor_operands(&self, _: Successor) -> Range<usize> {
        1..1 + self.args.len()
    }
}
