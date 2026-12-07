//! index 方言的规范化规则（MLIR `IndexOps.cpp` 的 `canonicalize`）。
//!
//! - 结合且交换的二元 op（add、mul、maxs、maxu、mins、minu、and、or、xor）：`op(op(x, c1), c2)` → `op(x, op(c2, c1))`，
//!   常量部分要能折成常量（同折叠的规则：除了加乘与位运算，64 位、32 位结果要一致）。
//! - `cmp(x - y, 0)` → `cmp(x, y)`；`cmp(0, x - y)` → `cmp(y, x)`。

use core::cmp::Ordering;

use mlircontext::{ApInt, Const, IntoStatic, OpId, Scalar, Type, ValueId};
use mlirformat::dialects::index;

use super::{Rewriter, Rule, RuleTable};

pub(super) fn register(t: &mut RuleTable) {
    t.add(AddConstants)
        .add(MulConstants)
        .add(MaxSConstants)
        .add(MaxUConstants)
        .add(MinSConstants)
        .add(MinUConstants)
        .add(AndConstants)
        .add(OrConstants)
        .add(XOrConstants)
        .add(CmpOfSub);
}


/// 常量部分 `f(c2, c1)`：`checked` 时 64 位、32 位结果截断后要一致
fn combine(c2: ApInt, c1: ApInt, checked: bool, f: fn(ApInt, ApInt) -> ApInt) -> Option<ApInt> {
    let r = f(c2, c1);
    if checked && r.trunc(32) != f(c2.trunc(32), c1.trunc(32)) {
        return None;
    }
    Some(r)
}

/// 在 `before` 之前建 `index.constant v`
fn constant(rw: &mut Rewriter<'_, '_>, v: ApInt, before: OpId) -> ValueId {
    let k = Const {
        ty: Type::Index,
        values: alloc::vec![Scalar::Int(v)],
        elements: false,
    };
    let c = index::ConstantOp {
        value: mlircontext::Attribute::from(k).into_static(),
        result: Type::Index,
        ..Default::default()
    };
    let o = rw.create(&c, before);
    rw.ssa().op_ref(o).result(0)
}

/// 匹配 `op(op(x, c1), c2)`（内层由 `inner` 取出 `(x, c1)`）：返回 `(x, c)`，`c` 是新建的合并常量
fn match_constants(rw: &mut Rewriter<'_, '_>, rhs: ValueId, inner: Option<(ValueId, ValueId)>, op: OpId, checked: bool, f: fn(ApInt, ApInt) -> ApInt) -> Option<(ValueId, ValueId)> {
    let c2 = rw.behaviors().fold().constant_of(rw.ctx(), rw.ssa(), rhs).and_then(|k| k.scalar_index())?;
    let (x, c1v) = inner?;
    let c1 = rw.behaviors().fold().constant_of(rw.ctx(), rw.ssa(), c1v).and_then(|k| k.scalar_index())?;
    let c = combine(c2, c1, checked, f)?;
    Some((x, constant(rw, c, op)))
}

fn smax(a: ApInt, b: ApInt) -> ApInt {
    if a.scmp(b) == Ordering::Greater { a } else { b }
}

fn umax(a: ApInt, b: ApInt) -> ApInt {
    if a.ucmp(b) == Ordering::Greater { a } else { b }
}

fn smin(a: ApInt, b: ApInt) -> ApInt {
    if a.scmp(b) == Ordering::Less { a } else { b }
}

fn umin(a: ApInt, b: ApInt) -> ApInt {
    if a.ucmp(b) == Ordering::Less { a } else { b }
}

/// add(add(x, c1), c2) → add(x, c2 + c1)
struct AddConstants;

impl<'a> Rule<'a> for AddConstants {
    type Root = index::AddOp;

    fn rewrite(&self, r: &index::AddOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let inner = rw.ssa().value(r.lhs).defining::<index::AddOp>().map(|i| (i.lhs, i.rhs));
        let Some((x, c)) = match_constants(rw, r.rhs, inner, op, false, ApInt::add) else { return false };
        let n = rw.create(&index::AddOp { lhs: x, rhs: c, result: Type::Index, ..Default::default() }, op);
        let v = rw.ssa().op_ref(n).result(0);
        rw.replace(op, &[v]);
        true
    }
}

/// mul(mul(x, c1), c2) → mul(x, c2 * c1)
struct MulConstants;

impl<'a> Rule<'a> for MulConstants {
    type Root = index::MulOp;

    fn rewrite(&self, r: &index::MulOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let inner = rw.ssa().value(r.lhs).defining::<index::MulOp>().map(|i| (i.lhs, i.rhs));
        let Some((x, c)) = match_constants(rw, r.rhs, inner, op, false, ApInt::mul) else { return false };
        let n = rw.create(&index::MulOp { lhs: x, rhs: c, result: Type::Index, ..Default::default() }, op);
        let v = rw.ssa().op_ref(n).result(0);
        rw.replace(op, &[v]);
        true
    }
}

/// maxs(maxs(x, c1), c2) → maxs(x, maxs(c2, c1))
struct MaxSConstants;

impl<'a> Rule<'a> for MaxSConstants {
    type Root = index::MaxSOp;

    fn rewrite(&self, r: &index::MaxSOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let inner = rw.ssa().value(r.lhs).defining::<index::MaxSOp>().map(|i| (i.lhs, i.rhs));
        let Some((x, c)) = match_constants(rw, r.rhs, inner, op, true, smax) else { return false };
        let n = rw.create(&index::MaxSOp { lhs: x, rhs: c, result: Type::Index, ..Default::default() }, op);
        let v = rw.ssa().op_ref(n).result(0);
        rw.replace(op, &[v]);
        true
    }
}

/// maxu(maxu(x, c1), c2) → maxu(x, maxu(c2, c1))
struct MaxUConstants;

impl<'a> Rule<'a> for MaxUConstants {
    type Root = index::MaxUOp;

    fn rewrite(&self, r: &index::MaxUOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let inner = rw.ssa().value(r.lhs).defining::<index::MaxUOp>().map(|i| (i.lhs, i.rhs));
        let Some((x, c)) = match_constants(rw, r.rhs, inner, op, true, umax) else { return false };
        let n = rw.create(&index::MaxUOp { lhs: x, rhs: c, result: Type::Index, ..Default::default() }, op);
        let v = rw.ssa().op_ref(n).result(0);
        rw.replace(op, &[v]);
        true
    }
}

/// mins(mins(x, c1), c2) → mins(x, mins(c2, c1))
struct MinSConstants;

impl<'a> Rule<'a> for MinSConstants {
    type Root = index::MinSOp;

    fn rewrite(&self, r: &index::MinSOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let inner = rw.ssa().value(r.lhs).defining::<index::MinSOp>().map(|i| (i.lhs, i.rhs));
        let Some((x, c)) = match_constants(rw, r.rhs, inner, op, true, smin) else { return false };
        let n = rw.create(&index::MinSOp { lhs: x, rhs: c, result: Type::Index, ..Default::default() }, op);
        let v = rw.ssa().op_ref(n).result(0);
        rw.replace(op, &[v]);
        true
    }
}

/// minu(minu(x, c1), c2) → minu(x, minu(c2, c1))
struct MinUConstants;

impl<'a> Rule<'a> for MinUConstants {
    type Root = index::MinUOp;

    fn rewrite(&self, r: &index::MinUOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let inner = rw.ssa().value(r.lhs).defining::<index::MinUOp>().map(|i| (i.lhs, i.rhs));
        let Some((x, c)) = match_constants(rw, r.rhs, inner, op, true, umin) else { return false };
        let n = rw.create(&index::MinUOp { lhs: x, rhs: c, result: Type::Index, ..Default::default() }, op);
        let v = rw.ssa().op_ref(n).result(0);
        rw.replace(op, &[v]);
        true
    }
}

/// and(and(x, c1), c2) → and(x, c2 & c1)
struct AndConstants;

impl<'a> Rule<'a> for AndConstants {
    type Root = index::AndOp;

    fn rewrite(&self, r: &index::AndOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let inner = rw.ssa().value(r.lhs).defining::<index::AndOp>().map(|i| (i.lhs, i.rhs));
        let Some((x, c)) = match_constants(rw, r.rhs, inner, op, false, ApInt::and) else { return false };
        let n = rw.create(&index::AndOp { lhs: x, rhs: c, result: Type::Index, ..Default::default() }, op);
        let v = rw.ssa().op_ref(n).result(0);
        rw.replace(op, &[v]);
        true
    }
}

/// or(or(x, c1), c2) → or(x, c2 | c1)
struct OrConstants;

impl<'a> Rule<'a> for OrConstants {
    type Root = index::OrOp;

    fn rewrite(&self, r: &index::OrOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let inner = rw.ssa().value(r.lhs).defining::<index::OrOp>().map(|i| (i.lhs, i.rhs));
        let Some((x, c)) = match_constants(rw, r.rhs, inner, op, false, ApInt::or) else { return false };
        let n = rw.create(&index::OrOp { lhs: x, rhs: c, result: Type::Index, ..Default::default() }, op);
        let v = rw.ssa().op_ref(n).result(0);
        rw.replace(op, &[v]);
        true
    }
}

/// xor(xor(x, c1), c2) → xor(x, c2 ^ c1)
struct XOrConstants;

impl<'a> Rule<'a> for XOrConstants {
    type Root = index::XOrOp;

    fn rewrite(&self, r: &index::XOrOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let inner = rw.ssa().value(r.lhs).defining::<index::XOrOp>().map(|i| (i.lhs, i.rhs));
        let Some((x, c)) = match_constants(rw, r.rhs, inner, op, false, ApInt::xor) else { return false };
        let n = rw.create(&index::XOrOp { lhs: x, rhs: c, result: Type::Index, ..Default::default() }, op);
        let v = rw.ssa().op_ref(n).result(0);
        rw.replace(op, &[v]);
        true
    }
}

/// cmp(x - y, 0) → cmp(x, y)；cmp(0, x - y) → cmp(y, x)
struct CmpOfSub;

impl<'a> Rule<'a> for CmpOfSub {
    type Root = index::CmpOp;

    fn rewrite(&self, r: &index::CmpOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let zero = |v| rw.behaviors().fold().constant_of(rw.ctx(), rw.ssa(), v).and_then(|k| k.scalar_index()).is_some_and(ApInt::is_zero);
        let (rhs_zero, lhs_zero) = (zero(r.rhs), zero(r.lhs));
        if !rhs_zero && !lhs_zero {
            return false;
        }
        let Some(sub) = rw.ssa().value(if rhs_zero { r.lhs } else { r.rhs }).defining::<index::SubOp>() else { return false };
        let (lhs, rhs) = if rhs_zero { (sub.lhs, sub.rhs) } else { (sub.rhs, sub.lhs) };
        let n = rw.create(
            &index::CmpOp {
                pred: r.pred,
                lhs,
                rhs,
                result: r.result.clone(),
                ..Default::default()
            },
            op,
        );
        let v = rw.ssa().op_ref(n).result(0);
        rw.replace(op, &[v]);
        true
    }
}
