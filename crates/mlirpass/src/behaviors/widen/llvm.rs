//! llvm 方言逐元素 op 的 [`Widen`] 实现：每个 op 自己说问目标的内容、自己建向量版。

use mlircontext::{Op, OpId, Ty, TypeData, ValueId};
use mlirformat::dialects::llvm;
use mlircontext::{At, StaticSingleAssignment};

use super::{Lanes, Reduction, Widen, WidenTable};
use crate::consts::ConstQuery;
use crate::behaviors::{ReduceKind, VecOp};

/// 值 `v` 的道宽与是否浮点（整数 / f32 / f64）
fn lane_of(ssa: &StaticSingleAssignment<'_>, v: ValueId) -> Option<(u32, bool)> {
    let t = ssa.value(v).ty();
    if let Some((w, _)) = t.int_width() {
        return Some((w, false));
    }
    match t {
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
    Some(Lanes { op, lane: int_lane(ssa, ssa.op(at).result(0))?, float: false })
}

/// 本 op 结果的浮点道宽配上 `op`
fn float_res(ssa: &StaticSingleAssignment<'_>, at: OpId, op: VecOp) -> Option<Lanes> {
    Some(Lanes { op, lane: float_lane(ssa, ssa.op(at).result(0))?, float: true })
}

/// 在 `at` 处插入 op `x`，给出它的结果
fn put<'a, T: Op>(ssa: &mut StaticSingleAssignment<'_>, x: &T, at: At) -> ValueId {
    let name: alloc::string::String = [T::DIALECT, ".", T::NAME].concat();
    let o = ssa.create(Str::from(name), x.state(ssa.cfg().interners()));
    ssa.op_mut(o).insert(at);
    ssa.op(o).result(0)
}

pub(super) fn register(t: &mut WidenTable) {
    t.add::<llvm::AddOp>();
    t.add::<llvm::ByteSwapOp>();
    t.add::<llvm::SubOp>();
    t.add::<llvm::MulOp>();
    t.add::<llvm::UDivOp>();
    t.add::<llvm::URemOp>();
    t.add::<llvm::AndOp>();
    t.add::<llvm::OrOp>();
    t.add::<llvm::XOrOp>();
    t.add::<llvm::ShlOp>();
    t.add::<llvm::LShrOp>();
    t.add::<llvm::AShrOp>();
    t.add::<llvm::UMinOp>();
    t.add::<llvm::UMaxOp>();
    t.add::<llvm::SMinOp>();
    t.add::<llvm::SMaxOp>();
    t.add::<llvm::FAddOp>();
    t.add::<llvm::FSubOp>();
    t.add::<llvm::FMulOp>();
    t.add::<llvm::FDivOp>();
    t.add::<llvm::FNegOp>();
    t.add::<llvm::ICmpOp>();
    t.add::<llvm::FCmpOp>();
    t.add::<llvm::SelectOp>();
    t.add::<llvm::ZExtOp>();
    t.add::<llvm::SExtOp>();
    t.add::<llvm::TruncOp>();
    t.add::<llvm::UIToFPOp>();
    t.add::<llvm::SIToFPOp>();
    t.add::<llvm::FPToUIOp>();
    t.add::<llvm::FPToSIOp>();
    t.add::<llvm::FPExtOp>();
    t.add::<llvm::FPTruncOp>();
}

impl<'a> Widen<'a> for llvm::AddOp {
    fn lanes(&self, ssa: &StaticSingleAssignment<'_>, op: OpId) -> Option<Lanes> {
        int_res(ssa, op, VecOp::Add)
    }

    fn widen(&self, ssa: &mut StaticSingleAssignment<'_>, xs: &[ValueId], res: Ty, at: At) -> ValueId {
        let h_res = ssa.cfg().interners().legacy_ty(&res);
        put(ssa, &llvm::AddOp { lhs: xs[0], rhs: xs[1], res: h_res, ..self.clone() }, at)
    }

    fn reduction(&self) -> Option<(Reduction, ValueId, ValueId)> {
        Some((Reduction::Int(ReduceKind::Add), self.lhs, self.rhs))
    }
}

impl<'a> Widen<'a> for llvm::SubOp {
    fn lanes(&self, ssa: &StaticSingleAssignment<'_>, op: OpId) -> Option<Lanes> {
        int_res(ssa, op, VecOp::Sub)
    }

    fn widen(&self, ssa: &mut StaticSingleAssignment<'_>, xs: &[ValueId], res: Ty, at: At) -> ValueId {
        let h_res = ssa.cfg().interners().legacy_ty(&res);
        put(ssa, &llvm::SubOp { lhs: xs[0], rhs: xs[1], res: h_res, ..self.clone() }, at)
    }
}

impl<'a> Widen<'a> for llvm::MulOp {
    fn lanes(&self, ssa: &StaticSingleAssignment<'_>, op: OpId) -> Option<Lanes> {
        int_res(ssa, op, VecOp::Mul)
    }

    fn widen(&self, ssa: &mut StaticSingleAssignment<'_>, xs: &[ValueId], res: Ty, at: At) -> ValueId {
        let h_res = ssa.cfg().interners().legacy_ty(&res);
        put(ssa, &llvm::MulOp { lhs: xs[0], rhs: xs[1], res: h_res, ..self.clone() }, at)
    }

    fn reduction(&self) -> Option<(Reduction, ValueId, ValueId)> {
        Some((Reduction::Int(ReduceKind::Mul), self.lhs, self.rhs))
    }
}

/// 除以常量 `d` 的无符号除法 / 取余能按道做：道宽 32（`llvm-div-by-constant` 只降 vector<4xi32>）、`d` 不是 0 / 1 / 2 的幂（instcombine 已改移位）时，
/// `llvm-div-by-constant` 把向量版改成魔数的加宽乘（umull）加移位，问目标的是加宽乘
fn udiv_const_lanes(ssa: &StaticSingleAssignment<'_>, op: OpId, d: ValueId) -> Option<Lanes> {
    let w = int_lane(ssa, ssa.op(op).result(0)).filter(|&w| w == 32)?;
    let dv = ssa.const_int(d).and_then(|c| c.as_u64())?;
    if dv < 2 || dv >= 1u64 << w || dv.is_power_of_two() {
        return None;
    }
    Some(Lanes { op: VecOp::MulWide { signed: false }, lane: w, float: false })
}

impl<'a> Widen<'a> for llvm::UDivOp {
    fn lanes(&self, ssa: &StaticSingleAssignment<'_>, op: OpId) -> Option<Lanes> {
        udiv_const_lanes(ssa, op, self.rhs)
    }

    fn widen(&self, ssa: &mut StaticSingleAssignment<'_>, xs: &[ValueId], res: Ty, at: At) -> ValueId {
        let h_res = ssa.cfg().interners().legacy_ty(&res);
        put(ssa, &llvm::UDivOp { lhs: xs[0], rhs: xs[1], res: h_res, ..self.clone() }, at)
    }
}

impl<'a> Widen<'a> for llvm::URemOp {
    fn lanes(&self, ssa: &StaticSingleAssignment<'_>, op: OpId) -> Option<Lanes> {
        udiv_const_lanes(ssa, op, self.rhs)
    }

    fn widen(&self, ssa: &mut StaticSingleAssignment<'_>, xs: &[ValueId], res: Ty, at: At) -> ValueId {
        let h_res = ssa.cfg().interners().legacy_ty(&res);
        put(ssa, &llvm::URemOp { lhs: xs[0], rhs: xs[1], res: h_res, ..self.clone() }, at)
    }
}

impl<'a> Widen<'a> for llvm::AndOp {
    fn lanes(&self, ssa: &StaticSingleAssignment<'_>, op: OpId) -> Option<Lanes> {
        int_res(ssa, op, VecOp::And)
    }

    fn widen(&self, ssa: &mut StaticSingleAssignment<'_>, xs: &[ValueId], res: Ty, at: At) -> ValueId {
        let h_res = ssa.cfg().interners().legacy_ty(&res);
        put(ssa, &llvm::AndOp { lhs: xs[0], rhs: xs[1], res: h_res, ..self.clone() }, at)
    }

    fn reduction(&self) -> Option<(Reduction, ValueId, ValueId)> {
        Some((Reduction::Int(ReduceKind::And), self.lhs, self.rhs))
    }
}

impl<'a> Widen<'a> for llvm::OrOp {
    fn lanes(&self, ssa: &StaticSingleAssignment<'_>, op: OpId) -> Option<Lanes> {
        int_res(ssa, op, VecOp::Or)
    }

    fn widen(&self, ssa: &mut StaticSingleAssignment<'_>, xs: &[ValueId], res: Ty, at: At) -> ValueId {
        let h_res = ssa.cfg().interners().legacy_ty(&res);
        put(ssa, &llvm::OrOp { lhs: xs[0], rhs: xs[1], res: h_res, ..self.clone() }, at)
    }

    fn reduction(&self) -> Option<(Reduction, ValueId, ValueId)> {
        Some((Reduction::Int(ReduceKind::Or), self.lhs, self.rhs))
    }
}

impl<'a> Widen<'a> for llvm::XOrOp {
    fn lanes(&self, ssa: &StaticSingleAssignment<'_>, op: OpId) -> Option<Lanes> {
        int_res(ssa, op, VecOp::Xor)
    }

    fn widen(&self, ssa: &mut StaticSingleAssignment<'_>, xs: &[ValueId], res: Ty, at: At) -> ValueId {
        let h_res = ssa.cfg().interners().legacy_ty(&res);
        put(ssa, &llvm::XOrOp { lhs: xs[0], rhs: xs[1], res: h_res, ..self.clone() }, at)
    }

    fn reduction(&self) -> Option<(Reduction, ValueId, ValueId)> {
        Some((Reduction::Int(ReduceKind::Xor), self.lhs, self.rhs))
    }
}

impl<'a> Widen<'a> for llvm::ShlOp {
    fn lanes(&self, ssa: &StaticSingleAssignment<'_>, op: OpId) -> Option<Lanes> {
        int_res(ssa, op, if ssa.const_int(self.rhs).is_some() { VecOp::Shl } else { VecOp::ShlVar })
    }

    fn widen(&self, ssa: &mut StaticSingleAssignment<'_>, xs: &[ValueId], res: Ty, at: At) -> ValueId {
        let h_res = ssa.cfg().interners().legacy_ty(&res);
        put(ssa, &llvm::ShlOp { lhs: xs[0], rhs: xs[1], res: h_res, ..self.clone() }, at)
    }
}

impl<'a> Widen<'a> for llvm::LShrOp {
    fn lanes(&self, ssa: &StaticSingleAssignment<'_>, op: OpId) -> Option<Lanes> {
        int_res(ssa, op, if ssa.const_int(self.rhs).is_some() { VecOp::LShr } else { VecOp::LShrVar })
    }

    fn widen(&self, ssa: &mut StaticSingleAssignment<'_>, xs: &[ValueId], res: Ty, at: At) -> ValueId {
        let h_res = ssa.cfg().interners().legacy_ty(&res);
        put(ssa, &llvm::LShrOp { lhs: xs[0], rhs: xs[1], res: h_res, ..self.clone() }, at)
    }
}

impl<'a> Widen<'a> for llvm::AShrOp {
    fn lanes(&self, ssa: &StaticSingleAssignment<'_>, op: OpId) -> Option<Lanes> {
        int_res(ssa, op, if ssa.const_int(self.rhs).is_some() { VecOp::AShr } else { VecOp::AShrVar })
    }

    fn widen(&self, ssa: &mut StaticSingleAssignment<'_>, xs: &[ValueId], res: Ty, at: At) -> ValueId {
        let h_res = ssa.cfg().interners().legacy_ty(&res);
        put(ssa, &llvm::AShrOp { lhs: xs[0], rhs: xs[1], res: h_res, ..self.clone() }, at)
    }
}

impl<'a> Widen<'a> for llvm::UMinOp {
    fn lanes(&self, ssa: &StaticSingleAssignment<'_>, op: OpId) -> Option<Lanes> {
        int_res(ssa, op, VecOp::UMin)
    }

    fn widen(&self, ssa: &mut StaticSingleAssignment<'_>, xs: &[ValueId], res: Ty, at: At) -> ValueId {
        let h_res = ssa.cfg().interners().legacy_ty(&res);
        put(ssa, &llvm::UMinOp { a: xs[0], b: xs[1], res: h_res, ..self.clone() }, at)
    }

    fn reduction(&self) -> Option<(Reduction, ValueId, ValueId)> {
        Some((Reduction::Int(ReduceKind::UMin), self.a, self.b))
    }
}

impl<'a> Widen<'a> for llvm::UMaxOp {
    fn lanes(&self, ssa: &StaticSingleAssignment<'_>, op: OpId) -> Option<Lanes> {
        int_res(ssa, op, VecOp::UMax)
    }

    fn widen(&self, ssa: &mut StaticSingleAssignment<'_>, xs: &[ValueId], res: Ty, at: At) -> ValueId {
        let h_res = ssa.cfg().interners().legacy_ty(&res);
        put(ssa, &llvm::UMaxOp { a: xs[0], b: xs[1], res: h_res, ..self.clone() }, at)
    }

    fn reduction(&self) -> Option<(Reduction, ValueId, ValueId)> {
        Some((Reduction::Int(ReduceKind::UMax), self.a, self.b))
    }
}

impl<'a> Widen<'a> for llvm::SMinOp {
    fn lanes(&self, ssa: &StaticSingleAssignment<'_>, op: OpId) -> Option<Lanes> {
        int_res(ssa, op, VecOp::SMin)
    }

    fn widen(&self, ssa: &mut StaticSingleAssignment<'_>, xs: &[ValueId], res: Ty, at: At) -> ValueId {
        let h_res = ssa.cfg().interners().legacy_ty(&res);
        put(ssa, &llvm::SMinOp { a: xs[0], b: xs[1], res: h_res, ..self.clone() }, at)
    }

    fn reduction(&self) -> Option<(Reduction, ValueId, ValueId)> {
        Some((Reduction::Int(ReduceKind::SMin), self.a, self.b))
    }
}

impl<'a> Widen<'a> for llvm::SMaxOp {
    fn lanes(&self, ssa: &StaticSingleAssignment<'_>, op: OpId) -> Option<Lanes> {
        int_res(ssa, op, VecOp::SMax)
    }

    fn widen(&self, ssa: &mut StaticSingleAssignment<'_>, xs: &[ValueId], res: Ty, at: At) -> ValueId {
        let h_res = ssa.cfg().interners().legacy_ty(&res);
        put(ssa, &llvm::SMaxOp { a: xs[0], b: xs[1], res: h_res, ..self.clone() }, at)
    }

    fn reduction(&self) -> Option<(Reduction, ValueId, ValueId)> {
        Some((Reduction::Int(ReduceKind::SMax), self.a, self.b))
    }
}

impl<'a> Widen<'a> for llvm::FAddOp {
    fn lanes(&self, ssa: &StaticSingleAssignment<'_>, op: OpId) -> Option<Lanes> {
        float_res(ssa, op, VecOp::FAdd)
    }

    fn widen(&self, ssa: &mut StaticSingleAssignment<'_>, xs: &[ValueId], res: Ty, at: At) -> ValueId {
        let h_res = ssa.cfg().interners().legacy_ty(&res);
        put(ssa, &llvm::FAddOp { lhs: xs[0], rhs: xs[1], res: h_res, ..self.clone() }, at)
    }

    fn reduction(&self) -> Option<(Reduction, ValueId, ValueId)> {
        Some((Reduction::Ordered, self.lhs, self.rhs))
    }
}

impl<'a> Widen<'a> for llvm::FSubOp {
    fn lanes(&self, ssa: &StaticSingleAssignment<'_>, op: OpId) -> Option<Lanes> {
        float_res(ssa, op, VecOp::FSub)
    }

    fn widen(&self, ssa: &mut StaticSingleAssignment<'_>, xs: &[ValueId], res: Ty, at: At) -> ValueId {
        let h_res = ssa.cfg().interners().legacy_ty(&res);
        put(ssa, &llvm::FSubOp { lhs: xs[0], rhs: xs[1], res: h_res, ..self.clone() }, at)
    }
}

impl<'a> Widen<'a> for llvm::FMulOp {
    fn lanes(&self, ssa: &StaticSingleAssignment<'_>, op: OpId) -> Option<Lanes> {
        float_res(ssa, op, VecOp::FMul)
    }

    fn widen(&self, ssa: &mut StaticSingleAssignment<'_>, xs: &[ValueId], res: Ty, at: At) -> ValueId {
        let h_res = ssa.cfg().interners().legacy_ty(&res);
        put(ssa, &llvm::FMulOp { lhs: xs[0], rhs: xs[1], res: h_res, ..self.clone() }, at)
    }

    fn reduction(&self) -> Option<(Reduction, ValueId, ValueId)> {
        Some((Reduction::Ordered, self.lhs, self.rhs))
    }
}

impl<'a> Widen<'a> for llvm::FDivOp {
    fn lanes(&self, ssa: &StaticSingleAssignment<'_>, op: OpId) -> Option<Lanes> {
        float_res(ssa, op, VecOp::FDiv)
    }

    fn widen(&self, ssa: &mut StaticSingleAssignment<'_>, xs: &[ValueId], res: Ty, at: At) -> ValueId {
        let h_res = ssa.cfg().interners().legacy_ty(&res);
        put(ssa, &llvm::FDivOp { lhs: xs[0], rhs: xs[1], res: h_res, ..self.clone() }, at)
    }
}

impl<'a> Widen<'a> for llvm::FNegOp {
    fn lanes(&self, ssa: &StaticSingleAssignment<'_>, op: OpId) -> Option<Lanes> {
        float_res(ssa, op, VecOp::FNeg)
    }

    fn widen(&self, ssa: &mut StaticSingleAssignment<'_>, xs: &[ValueId], res: Ty, at: At) -> ValueId {
        let h_res = ssa.cfg().interners().legacy_ty(&res);
        put(ssa, &llvm::FNegOp { operand: xs[0], res: h_res, ..self.clone() }, at)
    }
}

/// 比较：问操作数的道宽，结果是 `i1` 向量
impl<'a> Widen<'a> for llvm::ICmpOp {
    fn lanes(&self, ssa: &StaticSingleAssignment<'_>, _op: OpId) -> Option<Lanes> {
        Some(Lanes { op: VecOp::ICmp, lane: int_lane(ssa, self.lhs)?, float: false })
    }

    fn widen(&self, ssa: &mut StaticSingleAssignment<'_>, xs: &[ValueId], res: Ty, at: At) -> ValueId {
        let h_res = ssa.cfg().interners().legacy_ty(&res);
        put(ssa, &llvm::ICmpOp { lhs: xs[0], rhs: xs[1], res: h_res, ..self.clone() }, at)
    }
}

/// 浮点比较：问操作数的道宽（浮点），结果是 `i1` 向量（Rust `as` 浮点转整数的夹逼链里的上下界与 NaN 判断）
impl<'a> Widen<'a> for llvm::FCmpOp {
    fn lanes(&self, ssa: &StaticSingleAssignment<'_>, _op: OpId) -> Option<Lanes> {
        Some(Lanes { op: VecOp::FCmp, lane: float_lane(ssa, self.lhs)?, float: true })
    }

    fn widen(&self, ssa: &mut StaticSingleAssignment<'_>, xs: &[ValueId], res: Ty, at: At) -> ValueId {
        let h_res = ssa.cfg().interners().legacy_ty(&res);
        put(ssa, &llvm::FCmpOp { lhs: xs[0], rhs: xs[1], res: h_res, ..self.clone() }, at)
    }
}

impl<'a> Widen<'a> for llvm::SelectOp {
    fn lanes(&self, ssa: &StaticSingleAssignment<'_>, op: OpId) -> Option<Lanes> {
        let (lane, float) = lane_of(ssa, ssa.op(op).result(0))?;
        Some(Lanes { op: VecOp::Select, lane, float })
    }

    fn widen(&self, ssa: &mut StaticSingleAssignment<'_>, xs: &[ValueId], res: Ty, at: At) -> ValueId {
        let h_res = ssa.cfg().interners().legacy_ty(&res);
        put(ssa, &llvm::SelectOp { condition: xs[0], true_value: xs[1], false_value: xs[2], res: h_res, ..self.clone() }, at)
    }
}

/// 扩展：问窄的一边（源）
impl<'a> Widen<'a> for llvm::ZExtOp {
    fn lanes(&self, ssa: &StaticSingleAssignment<'_>, _op: OpId) -> Option<Lanes> {
        Some(Lanes { op: VecOp::ZExt, lane: int_lane(ssa, self.arg)?, float: false })
    }

    fn widen(&self, ssa: &mut StaticSingleAssignment<'_>, xs: &[ValueId], res: Ty, at: At) -> ValueId {
        let h_res = ssa.cfg().interners().legacy_ty(&res);
        put(ssa, &llvm::ZExtOp { arg: xs[0], res: h_res, ..self.clone() }, at)
    }
}

impl<'a> Widen<'a> for llvm::SExtOp {
    fn lanes(&self, ssa: &StaticSingleAssignment<'_>, _op: OpId) -> Option<Lanes> {
        Some(Lanes { op: VecOp::SExt, lane: int_lane(ssa, self.arg)?, float: false })
    }

    fn widen(&self, ssa: &mut StaticSingleAssignment<'_>, xs: &[ValueId], res: Ty, at: At) -> ValueId {
        let h_res = ssa.cfg().interners().legacy_ty(&res);
        put(ssa, &llvm::SExtOp { arg: xs[0], res: h_res, ..self.clone() }, at)
    }
}

/// 截断：问窄的一边（结果）
impl<'a> Widen<'a> for llvm::TruncOp {
    fn lanes(&self, ssa: &StaticSingleAssignment<'_>, op: OpId) -> Option<Lanes> {
        int_res(ssa, op, VecOp::Trunc)
    }

    fn widen(&self, ssa: &mut StaticSingleAssignment<'_>, xs: &[ValueId], res: Ty, at: At) -> ValueId {
        let h_res = ssa.cfg().interners().legacy_ty(&res);
        put(ssa, &llvm::TruncOp { arg: xs[0], res: h_res, ..self.clone() }, at)
    }
}

/// 整数转浮点：问结果的浮点道宽，`from` 是整数道宽
impl<'a> Widen<'a> for llvm::UIToFPOp {
    fn lanes(&self, ssa: &StaticSingleAssignment<'_>, op: OpId) -> Option<Lanes> {
        float_res(ssa, op, VecOp::IToF { signed: false, from: int_lane(ssa, self.arg)? })
    }

    fn widen(&self, ssa: &mut StaticSingleAssignment<'_>, xs: &[ValueId], res: Ty, at: At) -> ValueId {
        let h_res = ssa.cfg().interners().legacy_ty(&res);
        put(ssa, &llvm::UIToFPOp { arg: xs[0], res: h_res, ..self.clone() }, at)
    }
}

impl<'a> Widen<'a> for llvm::SIToFPOp {
    fn lanes(&self, ssa: &StaticSingleAssignment<'_>, op: OpId) -> Option<Lanes> {
        float_res(ssa, op, VecOp::IToF { signed: true, from: int_lane(ssa, self.arg)? })
    }

    fn widen(&self, ssa: &mut StaticSingleAssignment<'_>, xs: &[ValueId], res: Ty, at: At) -> ValueId {
        let h_res = ssa.cfg().interners().legacy_ty(&res);
        put(ssa, &llvm::SIToFPOp { arg: xs[0], res: h_res, ..self.clone() }, at)
    }
}

/// 浮点转整数：问源的浮点道宽，`to` 是整数道宽
impl<'a> Widen<'a> for llvm::FPToUIOp {
    fn lanes(&self, ssa: &StaticSingleAssignment<'_>, op: OpId) -> Option<Lanes> {
        let to = int_lane(ssa, ssa.op(op).result(0))?;
        Some(Lanes { op: VecOp::FToI { signed: false, to }, lane: float_lane(ssa, self.arg)?, float: true })
    }

    fn widen(&self, ssa: &mut StaticSingleAssignment<'_>, xs: &[ValueId], res: Ty, at: At) -> ValueId {
        let h_res = ssa.cfg().interners().legacy_ty(&res);
        put(ssa, &llvm::FPToUIOp { arg: xs[0], res: h_res, ..self.clone() }, at)
    }
}

impl<'a> Widen<'a> for llvm::FPToSIOp {
    fn lanes(&self, ssa: &StaticSingleAssignment<'_>, op: OpId) -> Option<Lanes> {
        let to = int_lane(ssa, ssa.op(op).result(0))?;
        Some(Lanes { op: VecOp::FToI { signed: true, to }, lane: float_lane(ssa, self.arg)?, float: true })
    }

    fn widen(&self, ssa: &mut StaticSingleAssignment<'_>, xs: &[ValueId], res: Ty, at: At) -> ValueId {
        let h_res = ssa.cfg().interners().legacy_ty(&res);
        put(ssa, &llvm::FPToSIOp { arg: xs[0], res: h_res, ..self.clone() }, at)
    }
}

impl<'a> Widen<'a> for llvm::ByteSwapOp {
    fn lanes(&self, ssa: &StaticSingleAssignment<'_>, op: OpId) -> Option<Lanes> {
        int_res(ssa, op, VecOp::ByteSwap)
    }

    fn widen(&self, ssa: &mut StaticSingleAssignment<'_>, xs: &[ValueId], res: Ty, at: At) -> ValueId {
        let h_res = ssa.cfg().interners().legacy_ty(&res);
        put(ssa, &llvm::ByteSwapOp { in_: xs[0], res: h_res, ..self.clone() }, at)
    }
}

/// 浮点变宽：问窄的一边（源）
impl<'a> Widen<'a> for llvm::FPExtOp {
    fn lanes(&self, ssa: &StaticSingleAssignment<'_>, _op: OpId) -> Option<Lanes> {
        Some(Lanes { op: VecOp::FPExt, lane: float_lane(ssa, self.arg)?, float: true })
    }

    fn widen(&self, ssa: &mut StaticSingleAssignment<'_>, xs: &[ValueId], res: Ty, at: At) -> ValueId {
        let h_res = ssa.cfg().interners().legacy_ty(&res);
        put(ssa, &llvm::FPExtOp { arg: xs[0], res: h_res, ..self.clone() }, at)
    }
}

/// 浮点变窄：问窄的一边（结果）
impl<'a> Widen<'a> for llvm::FPTruncOp {
    fn lanes(&self, ssa: &StaticSingleAssignment<'_>, op: OpId) -> Option<Lanes> {
        float_res(ssa, op, VecOp::FPTrunc)
    }

    fn widen(&self, ssa: &mut StaticSingleAssignment<'_>, xs: &[ValueId], res: Ty, at: At) -> ValueId {
        let h_res = ssa.cfg().interners().legacy_ty(&res);
        put(ssa, &llvm::FPTruncOp { arg: xs[0], res: h_res, ..self.clone() }, at)
    }
}
