//! scf 方言的 region 分支（MLIR `SCF.cpp` 里各 op 的 `getSuccessorRegions` 等）

use alloc::vec;
use alloc::vec::Vec;
use core::ops::Range;

use mlircontext::{Attribute, Const, OpId, Type, ValueId};
use mlirformat::SsaCfg;
use mlirformat::dialects::{arith, scf};

use super::super::fold::has_flags;
use super::{BranchCx, Point, RegionBranch, RegionBranchTable, RegionTerminator, Successor};

pub(super) fn register(t: &mut RegionBranchTable) {
    t.add_op::<scf::For>()
        .add_op::<scf::If>()
        .add_op::<scf::While>()
        .add_op::<scf::ExecuteRegion>()
        .add_op::<scf::IndexSwitch>();
    t.add_terminator::<scf::YieldOp>().add_terminator::<scf::ConditionOp>();
}

/// 常量 `i1` 的值（`BoolAttr`）
fn bool_const(a: Option<mlircontext::Attribute<'static>>) -> Option<bool> {
    let k = Const::try_from(&a?).ok()?;
    if k.elements || k.ty.int_width()?.0 != 1 {
        return None;
    }
    Some(!k.values[0].int()?.is_zero())
}

/// 循环界：SSA 值，或静态写在属性里的 `index`（MLIR 的 `OpFoldResult`）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Bound {
    Value(ValueId),
    Index(i64),
}

/// `scf.for` 的静态迭代次数
pub(crate) fn static_trip_count(cx: &BranchCx<'_, '_>, f: &scf::For) -> Option<u128> {
    let konst = |v: ValueId| cx.constant(v);
    trip_count(cx.ssa(), &konst, Bound::Value(f.lower_bound), Bound::Value(f.upper_bound), Bound::Value(f.step), !f.unsigned_cmp)
}

/// 静态迭代次数（MLIR 的 `constantTripCount`，带 `computeUbMinusLb`）；`konst` 给出常量值
pub(crate) fn trip_count(ssa: &SsaCfg<'_>, konst: &dyn Fn(ValueId) -> Option<Attribute<'static>>, lb: Bound, ub: Bound, step: Bound, signed: bool) -> Option<u128> {
    // 位宽与是否 index：静态界是 index
    let kind = |b: Bound| match b {
        Bound::Index(_) => (64, true),
        Bound::Value(v) => match ssa.value_type(v) {
            Type::Index => (64, true),
            t => (t.int_width().map_or(64, |x| x.0), false),
        },
    };
    if kind(lb) != kind(ub) {
        return None;
    }
    let w = kind(lb).0;
    let mask = if w >= 128 { u128::MAX } else { (1u128 << w) - 1 };
    let sext = |x: u128| -> i128 { if w >= 128 { x as i128 } else { ((x << (128 - w)) as i128) >> (128 - w) } };
    let int = |b: Bound| match b {
        Bound::Index(i) => Some(i as u128 & mask),
        Bound::Value(v) => {
            let k = Const::try_from(&konst(v)?).ok()?;
            k.ty.element_type().int_width()?;
            Some(k.values.first()?.int()?.unsigned() & mask)
        }
    };
    if lb == ub {
        return Some(0);
    }
    if int(lb) == Some(0) && ub == step {
        return Some(1);
    }
    let step_c = int(step);
    if step_c == Some(0) {
        return None;
    }
    let diff = if let Some(l) = int(lb) {
        let u = int(ub)?;
        if if signed { sext(u) <= sext(l) } else { u <= l } {
            return Some(0);
        }
        u.wrapping_sub(l) & mask
    } else {
        if int(ub).is_some() {
            return None;
        }
        let (Bound::Value(lb), Bound::Value(ub)) = (lb, ub) else { return None };
        // ub = addi lb, c（带 nsw / nuw）
        let add = ssa.defining_op(ub).and_then(|d| ssa.get::<arith::AddI>(d))?;
        if !has_flags(&add.overflow_flags, if signed { &["nsw"] } else { &["nuw"] }) || add.lhs != lb {
            return None;
        }
        let k = Const::try_from(&konst(add.rhs)?).ok()?;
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
    fn successors(&self, cx: &BranchCx<'_, 'a>, _: OpId, from: Point) -> Vec<Successor> {
        if let Some(n) = static_trip_count(cx, self) {
            match from {
                Point::Parent => return vec![if n == 0 { Successor::Parent } else { Successor::Region(0) }],
                Point::Terminator(_) if n == 1 => return vec![Successor::Parent],
                _ => {}
            }
        }
        vec![Successor::Region(0), Successor::Parent]
    }

    fn entry_operands(&self, _: Successor) -> Range<usize> {
        3..3 + self.init_args.len()
    }

    fn inputs(&self, ssa: &SsaCfg<'a>, op: OpId, to: Successor) -> Range<usize> {
        match to {
            Successor::Region(_) => 1..ssa.regions(op).first().and_then(|&r| ssa.blocks(r).first()).map_or(1, |&b| ssa.args(b).len()),
            Successor::Parent => 0..ssa.results(op).len(),
        }
    }

    /// 归纳变量换成下界
    fn non_input_replacement(&self, ssa: &SsaCfg<'a>, op: OpId, v: ValueId) -> Option<ValueId> {
        let body = *ssa.blocks(*ssa.regions(op).first()?).first()?;
        (ssa.args(body).first() == Some(&v)).then_some(self.lower_bound)
    }
}

impl<'a> RegionBranch<'a> for scf::If {
    fn successors(&self, cx: &BranchCx<'_, 'a>, _: OpId, from: Point) -> Vec<Successor> {
        if let Point::Terminator(_) = from {
            return vec![Successor::Parent];
        }
        let else_empty = cx.ssa().blocks(self.else_region).is_empty();
        let c = bool_const(cx.operand_constant(self.condition));
        let mut out = Vec::new();
        if c != Some(false) {
            out.push(Successor::Region(0));
        }
        if c != Some(true) {
            out.push(if else_empty { Successor::Parent } else { Successor::Region(1) });
        }
        out
    }

    fn inputs(&self, ssa: &SsaCfg<'a>, op: OpId, to: Successor) -> Range<usize> {
        match to {
            Successor::Region(_) => 0..0,
            Successor::Parent => 0..ssa.results(op).len(),
        }
    }
}

impl<'a> RegionBranch<'a> for scf::While {
    fn successors(&self, cx: &BranchCx<'_, 'a>, _: OpId, from: Point) -> Vec<Successor> {
        let ssa = cx.ssa();
        let Point::Terminator(t) = from else { return vec![Successor::Region(0)] };
        // after 里的 yield 回到 before
        if ssa.parent_block(t).and_then(|b| ssa.block_parent(b)) == Some(self.after) {
            return vec![Successor::Region(0)];
        }
        // before 里的 scf.condition：可按操作数常量时用它自己的 getSuccessorRegions（after、op），
        // 否则用 WhileOp::getSuccessorRegions（op、after）
        if let Some(c) = bool_const(cx.operand_constant(ssa.operand(t, 0))) {
            return vec![if c { Successor::Region(1) } else { Successor::Parent }];
        }
        if cx.operand_consts {
            vec![Successor::Region(1), Successor::Parent]
        } else {
            vec![Successor::Parent, Successor::Region(1)]
        }
    }

    fn entry_operands(&self, _: Successor) -> Range<usize> {
        0..self.inits.len()
    }

    fn inputs(&self, ssa: &SsaCfg<'a>, op: OpId, to: Successor) -> Range<usize> {
        let args = |r| ssa.blocks(r).first().map_or(0, |&b| ssa.args(b).len());
        match to {
            Successor::Region(0) => 0..args(self.before),
            Successor::Region(_) => 0..args(self.after),
            Successor::Parent => 0..ssa.results(op).len(),
        }
    }
}

impl<'a> RegionBranch<'a> for scf::ExecuteRegion {
    fn successors(&self, _: &BranchCx<'_, 'a>, _: OpId, from: Point) -> Vec<Successor> {
        match from {
            Point::Parent => vec![Successor::Region(0)],
            Point::Terminator(_) => vec![Successor::Parent],
        }
    }

    fn inputs(&self, ssa: &SsaCfg<'a>, op: OpId, to: Successor) -> Range<usize> {
        match to {
            Successor::Region(_) => 0..0,
            Successor::Parent => 0..ssa.results(op).len(),
        }
    }

    fn inlinable(&self) -> bool {
        !self.no_inline
    }
}

impl<'a> RegionBranch<'a> for scf::IndexSwitch {
    fn successors(&self, cx: &BranchCx<'_, 'a>, op: OpId, from: Point) -> Vec<Successor> {
        if let Point::Terminator(_) = from {
            return vec![Successor::Parent];
        }
        let all = || (0..cx.ssa().regions(op).len()).map(Successor::Region).collect();
        let Some(k) = cx.operand_constant(self.arg).and_then(|a| Const::try_from(&a).ok()) else {
            return all();
        };
        let Some(v) = k.values.first().and_then(|s| s.int()) else { return all() };
        let cases = self.cases.dense_values().unwrap_or_default();
        match cases.iter().position(|&c| i128::from(c) == v.signed()) {
            Some(i) => vec![Successor::Region(1 + i)],
            None => vec![Successor::Region(0)],
        }
    }

    fn inputs(&self, ssa: &SsaCfg<'a>, op: OpId, to: Successor) -> Range<usize> {
        match to {
            Successor::Region(_) => 0..0,
            Successor::Parent => 0..ssa.results(op).len(),
        }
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
