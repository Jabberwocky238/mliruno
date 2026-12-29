//! 建向量值的公用小件：循环 / SLP 向量化与常量除法改写都用。

use mlircontext::{Attribute, Interners, Ty, Type, ValueId};
use mlirformat::At;
use mlirformat::dialects::llvm;

use crate::passes::conversions::Build;

/// `ty` 型整数常量（按无符号的位给）
pub(super) fn int_const(b: &mut Build<'_, '_>, ty: Ty, v: i64, at: At) -> ValueId {
    wide_const(b, ty, i128::from(v), at)
}

/// 同 [`int_const`]，值放不进 `i64` 时用
pub(super) fn wide_const(b: &mut Build<'_, '_>, ty: Ty, v: i128, at: At) -> ValueId {
    // 属性里的类型还是结构化的（S5 迁完后直接存句柄）
    let value = Attribute::of_int(v, b.ssa.interners().legacy_type(ty).clone());
    b.value(&llvm::ConstantOp { value, res: ty, ..Default::default() }, at)
}

/// `vector<vf x t>`；一道时就是 `t`
pub(super) fn vector_ty(itn: &Interners, t: Ty, vf: u64) -> Ty {
    if vf == 1 { t } else { itn.vector(&[vf as i64], t) }
}

/// 标量 `s` 铺满 `vt` 的各道（insertelement 进第 0 道再 shufflevector 全取第 0 道）
pub(super) fn splat(b: &mut Build<'_, '_>, s: ValueId, vt: Ty, at: At) -> ValueId {
    let Some((n, _)) = crate::alias::fixed_vector(b.ssa.interners().legacy_type(vt)) else { return s };
    let p = b.value(&llvm::PoisonOp { res: vt, ..Default::default() }, at);
    let zero = int_const(b, Ty::I64, 0, at);
    let v = b.value(&llvm::InsertElementOp { vector: p, value: s, position: zero, res: vt, ..Default::default() }, at);
    let mask = Attribute::DenseArray { ty: Type::int(32), values: (0..n).map(|_| 0).collect() };
    b.value(&llvm::ShuffleVectorOp { v1: v, v2: v, mask, res: vt, ..Default::default() }, at)
}
