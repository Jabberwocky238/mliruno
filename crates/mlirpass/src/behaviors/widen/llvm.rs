//! llvm 方言逐元素 op 的 [`Widen`] 实现：每个 op 自己说问目标的内容、自己建向量版。

use mlirformat::Shaped;
use mlircontext::{OpId, StaticSingleAssignment, TypeData, ValueId};
use mlirformat::dialects::llvm;

use super::{Lanes, Reduction};
use crate::consts::ConstQuery;
use crate::behaviors::{Behaviors, ReduceKind, VecOp};

/// 值 `v` 的道宽与是否浮点（整数 / f32 / f64）
fn lane_of(ssa: &StaticSingleAssignment<'_>, v: ValueId) -> Option<(u32, bool)> {
    let ctx = ssa.ctx();
    let t = ssa.value(v).ty();
    if let Some((w, _)) = Shaped::int_width_of(t, ctx) {
        return Some((w, false));
    }
    match ctx.ty_data(t) {
        TypeData::Float(mlircontext::FloatKind::F32) => Some((32, true)),
        TypeData::Float(mlircontext::FloatKind::F64) => Some((64, true)),
        _ => None,
    }
}

/// 整数道宽
fn int_lane(ssa: &StaticSingleAssignment<'_>, v: ValueId) -> Option<u32> {
    lane_of(ssa, v).filter(|&(_, f)| !f).map(|(w, _)| w)
}

/// 浮点道宽
fn float_lane(ssa: &StaticSingleAssignment<'_>, v: ValueId) -> Option<u32> {
    lane_of(ssa, v).filter(|&(_, f)| f).map(|(w, _)| w)
}

/// 本 op 结果的整数道宽配上 `op`
fn int_res(ssa: &StaticSingleAssignment<'_>, at: OpId, op: VecOp) -> Option<Lanes> {
    Some(Lanes { op, lane: int_lane(ssa, ssa.op(at).results()[0])?, float: false })
}

/// 本 op 结果的浮点道宽配上 `op`
fn float_res(ssa: &StaticSingleAssignment<'_>, at: OpId, op: VecOp) -> Option<Lanes> {
    Some(Lanes { op, lane: float_lane(ssa, ssa.op(at).results()[0])?, float: true })
}

pub(super) fn register(b: &mut Behaviors) {
    b.op::<llvm::AddOp>().widen_reducible(|_, ssa, id| int_res(ssa, id, VecOp::Add), |o, xs, res| llvm::AddOp { lhs: xs[0], rhs: xs[1], res, ..o.clone() }, |o| (Reduction::Int(ReduceKind::Add), o.lhs, o.rhs));
    b.op::<llvm::ByteSwapOp>().widen_with(|_, ssa, id| int_res(ssa, id, VecOp::ByteSwap), |o, xs, res| llvm::ByteSwapOp { in_: xs[0], res, ..o.clone() });
    b.op::<llvm::SubOp>().widen_with(|_, ssa, id| int_res(ssa, id, VecOp::Sub), |o, xs, res| llvm::SubOp { lhs: xs[0], rhs: xs[1], res, ..o.clone() });
    b.op::<llvm::MulOp>().widen_reducible(|_, ssa, id| int_res(ssa, id, VecOp::Mul), |o, xs, res| llvm::MulOp { lhs: xs[0], rhs: xs[1], res, ..o.clone() }, |o| (Reduction::Int(ReduceKind::Mul), o.lhs, o.rhs));
    b.op::<llvm::UDivOp>().widen_with(|o, ssa, id| udiv_const_lanes(ssa, id, o.rhs), |o, xs, res| llvm::UDivOp { lhs: xs[0], rhs: xs[1], res, ..o.clone() });
    b.op::<llvm::URemOp>().widen_with(|o, ssa, id| udiv_const_lanes(ssa, id, o.rhs), |o, xs, res| llvm::URemOp { lhs: xs[0], rhs: xs[1], res, ..o.clone() });
    b.op::<llvm::AndOp>().widen_reducible(|_, ssa, id| int_res(ssa, id, VecOp::And), |o, xs, res| llvm::AndOp { lhs: xs[0], rhs: xs[1], res, ..o.clone() }, |o| (Reduction::Int(ReduceKind::And), o.lhs, o.rhs));
    b.op::<llvm::OrOp>().widen_reducible(|_, ssa, id| int_res(ssa, id, VecOp::Or), |o, xs, res| llvm::OrOp { lhs: xs[0], rhs: xs[1], res, ..o.clone() }, |o| (Reduction::Int(ReduceKind::Or), o.lhs, o.rhs));
    b.op::<llvm::XOrOp>().widen_reducible(|_, ssa, id| int_res(ssa, id, VecOp::Xor), |o, xs, res| llvm::XOrOp { lhs: xs[0], rhs: xs[1], res, ..o.clone() }, |o| (Reduction::Int(ReduceKind::Xor), o.lhs, o.rhs));
    b.op::<llvm::ShlOp>().widen_with(|o, ssa, id| int_res(ssa, id, if ssa.const_int(o.rhs).is_some() { VecOp::Shl } else { VecOp::ShlVar }), |o, xs, res| llvm::ShlOp { lhs: xs[0], rhs: xs[1], res, ..o.clone() });
    b.op::<llvm::LShrOp>().widen_with(|o, ssa, id| int_res(ssa, id, if ssa.const_int(o.rhs).is_some() { VecOp::LShr } else { VecOp::LShrVar }), |o, xs, res| llvm::LShrOp { lhs: xs[0], rhs: xs[1], res, ..o.clone() });
    b.op::<llvm::AShrOp>().widen_with(|o, ssa, id| int_res(ssa, id, if ssa.const_int(o.rhs).is_some() { VecOp::AShr } else { VecOp::AShrVar }), |o, xs, res| llvm::AShrOp { lhs: xs[0], rhs: xs[1], res, ..o.clone() });
    b.op::<llvm::UMinOp>().widen_reducible(|_, ssa, id| int_res(ssa, id, VecOp::UMin), |o, xs, res| llvm::UMinOp { a: xs[0], b: xs[1], res, ..o.clone() }, |o| (Reduction::Int(ReduceKind::UMin), o.a, o.b));
    b.op::<llvm::UMaxOp>().widen_reducible(|_, ssa, id| int_res(ssa, id, VecOp::UMax), |o, xs, res| llvm::UMaxOp { a: xs[0], b: xs[1], res, ..o.clone() }, |o| (Reduction::Int(ReduceKind::UMax), o.a, o.b));
    b.op::<llvm::SMinOp>().widen_reducible(|_, ssa, id| int_res(ssa, id, VecOp::SMin), |o, xs, res| llvm::SMinOp { a: xs[0], b: xs[1], res, ..o.clone() }, |o| (Reduction::Int(ReduceKind::SMin), o.a, o.b));
    b.op::<llvm::SMaxOp>().widen_reducible(|_, ssa, id| int_res(ssa, id, VecOp::SMax), |o, xs, res| llvm::SMaxOp { a: xs[0], b: xs[1], res, ..o.clone() }, |o| (Reduction::Int(ReduceKind::SMax), o.a, o.b));
    b.op::<llvm::FAddOp>().widen_reducible(|_, ssa, id| float_res(ssa, id, VecOp::FAdd), |o, xs, res| llvm::FAddOp { lhs: xs[0], rhs: xs[1], res, ..o.clone() }, |o| (Reduction::Ordered, o.lhs, o.rhs));
    b.op::<llvm::FSubOp>().widen_with(|_, ssa, id| float_res(ssa, id, VecOp::FSub), |o, xs, res| llvm::FSubOp { lhs: xs[0], rhs: xs[1], res, ..o.clone() });
    b.op::<llvm::FMulOp>().widen_reducible(|_, ssa, id| float_res(ssa, id, VecOp::FMul), |o, xs, res| llvm::FMulOp { lhs: xs[0], rhs: xs[1], res, ..o.clone() }, |o| (Reduction::Ordered, o.lhs, o.rhs));
    b.op::<llvm::FDivOp>().widen_with(|_, ssa, id| float_res(ssa, id, VecOp::FDiv), |o, xs, res| llvm::FDivOp { lhs: xs[0], rhs: xs[1], res, ..o.clone() });
    b.op::<llvm::FNegOp>().widen_with(|_, ssa, id| float_res(ssa, id, VecOp::FNeg), |o, xs, res| llvm::FNegOp { operand: xs[0], res, ..o.clone() });
    // 比较：问操作数的道宽，结果是 `i1` 向量
    b.op::<llvm::ICmpOp>().widen_with(|o, ssa, _| Some(Lanes { op: VecOp::ICmp, lane: int_lane(ssa, o.lhs)?, float: false }), |o, xs, res| llvm::ICmpOp { lhs: xs[0], rhs: xs[1], res, ..o.clone() });
    // 浮点比较：问操作数的道宽（浮点），结果是 `i1` 向量（Rust `as` 浮点转整数的夹逼链里的上下界与 NaN 判断）
    b.op::<llvm::FCmpOp>().widen_with(|o, ssa, _| Some(Lanes { op: VecOp::FCmp, lane: float_lane(ssa, o.lhs)?, float: true }), |o, xs, res| llvm::FCmpOp { lhs: xs[0], rhs: xs[1], res, ..o.clone() });
    b.op::<llvm::SelectOp>().widen_with(|_, ssa, id| { let (lane, float) = lane_of(ssa, ssa.op(id).results()[0])?; Some(Lanes { op: VecOp::Select, lane, float }) }, |o, xs, res| llvm::SelectOp { condition: xs[0], true_value: xs[1], false_value: xs[2], res, ..o.clone() });
    // 扩展：问窄的一边（源）
    b.op::<llvm::ZExtOp>().widen_with(|o, ssa, _| Some(Lanes { op: VecOp::ZExt, lane: int_lane(ssa, o.arg)?, float: false }), |o, xs, res| llvm::ZExtOp { arg: xs[0], res, ..o.clone() });
    b.op::<llvm::SExtOp>().widen_with(|o, ssa, _| Some(Lanes { op: VecOp::SExt, lane: int_lane(ssa, o.arg)?, float: false }), |o, xs, res| llvm::SExtOp { arg: xs[0], res, ..o.clone() });
    // 截断：问窄的一边（结果）
    b.op::<llvm::TruncOp>().widen_with(|_, ssa, id| int_res(ssa, id, VecOp::Trunc), |o, xs, res| llvm::TruncOp { arg: xs[0], res, ..o.clone() });
    // 整数转浮点：问结果的浮点道宽，`from` 是整数道宽
    b.op::<llvm::UIToFPOp>().widen_with(|o, ssa, id| float_res(ssa, id, VecOp::IToF { signed: false, from: int_lane(ssa, o.arg)? }), |o, xs, res| llvm::UIToFPOp { arg: xs[0], res, ..o.clone() });
    b.op::<llvm::SIToFPOp>().widen_with(|o, ssa, id| float_res(ssa, id, VecOp::IToF { signed: true, from: int_lane(ssa, o.arg)? }), |o, xs, res| llvm::SIToFPOp { arg: xs[0], res, ..o.clone() });
    // 浮点转整数：问源的浮点道宽，`to` 是整数道宽
    b.op::<llvm::FPToUIOp>().widen_with(|o, ssa, id| { let to = int_lane(ssa, ssa.op(id).results()[0])?; Some(Lanes { op: VecOp::FToI { signed: false, to }, lane: float_lane(ssa, o.arg)?, float: true }) }, |o, xs, res| llvm::FPToUIOp { arg: xs[0], res, ..o.clone() });
    b.op::<llvm::FPToSIOp>().widen_with(|o, ssa, id| { let to = int_lane(ssa, ssa.op(id).results()[0])?; Some(Lanes { op: VecOp::FToI { signed: true, to }, lane: float_lane(ssa, o.arg)?, float: true }) }, |o, xs, res| llvm::FPToSIOp { arg: xs[0], res, ..o.clone() });
    // 浮点变宽：问窄的一边（源）
    b.op::<llvm::FPExtOp>().widen_with(|o, ssa, _| Some(Lanes { op: VecOp::FPExt, lane: float_lane(ssa, o.arg)?, float: true }), |o, xs, res| llvm::FPExtOp { arg: xs[0], res, ..o.clone() });
    // 浮点变窄：问窄的一边（结果）
    b.op::<llvm::FPTruncOp>().widen_with(|_, ssa, id| float_res(ssa, id, VecOp::FPTrunc), |o, xs, res| llvm::FPTruncOp { arg: xs[0], res, ..o.clone() });
}

/// 除以常量 `d` 的无符号除法 / 取余能按道做：道宽 32（`llvm-div-by-constant` 只降 vector<4xi32>）、`d` 不是 0 / 1 / 2 的幂（instcombine 已改移位）时，
/// `llvm-div-by-constant` 把向量版改成魔数的加宽乘（umull）加移位，问目标的是加宽乘
fn udiv_const_lanes(ssa: &StaticSingleAssignment<'_>, op: OpId, d: ValueId) -> Option<Lanes> {
    let w = int_lane(ssa, ssa.op(op).results()[0]).filter(|&w| w == 32)?;
    let dv = ssa.const_int(d).and_then(|c| c.as_u64())?;
    if dv < 2 || dv >= 1u64 << w || dv.is_power_of_two() {
        return None;
    }
    Some(Lanes { op: VecOp::MulWide { signed: false }, lane: w, float: false })
}
