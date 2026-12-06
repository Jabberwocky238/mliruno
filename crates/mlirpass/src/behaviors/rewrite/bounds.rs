//! 循环界、静态下标数组与 tensor 类型的公用小工具（MLIR 的 `OpFoldResult`、`dispatchIndexOpFoldResults`、
//! `getValueOrCreateConstantIndexOp`、`tensor::preservesStaticInformation` 一类）

use alloc::vec::Vec;

use mlircontext::{ApInt, Attribute, Const, OpId, Type, ValueId};
use mlirformat::dialects::arith;

use super::super::region_branch::{Bound, trip_count};
use super::Rewriter;

/// 静态数组里表示"这一项是动态值"（MLIR 的 `ShapedType::kDynamic`）
pub(super) const DYNAMIC: i64 = i64::MIN;

/// `v` 是标量整数常量时它的值（按符号扩展；MLIR 的 `getConstantIntValue`）
pub(super) fn const_int(rw: &Rewriter<'_, '_>, v: ValueId) -> Option<i64> {
    let k = Const::try_from(&rw.constant(v)?).ok()?;
    if k.elements {
        return None;
    }
    i64::try_from(k.values.first()?.int()?.signed()).ok()
}

/// 界的常量值
pub(super) fn bound_int(rw: &Rewriter<'_, '_>, b: Bound) -> Option<i64> {
    match b {
        Bound::Index(i) => Some(i),
        Bound::Value(v) => const_int(rw, v),
    }
}

/// 静态数组与动态值合成一列界（MLIR 的 `getMixedValues`）
pub(super) fn mixed(stat: &Attribute<'_>, dynamic: &[ValueId]) -> Vec<Bound> {
    let mut d = dynamic.iter();
    stat.dense_values()
        .unwrap_or_default()
        .into_iter()
        .map(|x| {
            if x == DYNAMIC {
                Bound::Value(*d.next().expect("动态值个数与静态数组一致"))
            } else {
                Bound::Index(x)
            }
        })
        .collect()
}

/// 一列界拆回动态值与静态数组（MLIR 的 `dispatchIndexOpFoldResults`）
pub(super) fn split(bs: &[Bound]) -> (Vec<ValueId>, Attribute<'static>) {
    let mut dynamic = Vec::new();
    let stat: Vec<i64> = bs
        .iter()
        .map(|b| match *b {
            Bound::Value(v) => {
                dynamic.push(v);
                DYNAMIC
            }
            Bound::Index(i) => i,
        })
        .collect();
    (dynamic, Attribute::dense_i64(&stat))
}

/// 常量值的界换成静态的（MLIR 的 `foldDynamicIndexList`）；有改动时为真
pub(super) fn fold_constants(rw: &Rewriter<'_, '_>, bs: &mut [Bound], non_negative: bool, non_zero: bool) -> bool {
    let mut changed = false;
    for b in bs {
        let Bound::Value(v) = *b else { continue };
        let Some(k) = const_int(rw, v) else { continue };
        if (non_negative && k < 0) || (non_zero && k == 0) {
            continue;
        }
        *b = Bound::Index(k);
        changed = true;
    }
    changed
}

/// 新建 `arith.constant k : index`
pub(super) fn index_constant(rw: &mut Rewriter<'_, '_>, k: i64, before: OpId) -> ValueId {
    let c = rw.create(
        &arith::Constant {
            value: Const::int(ApInt::new(64, i128::from(k)), Type::Index).into(),
            result: Type::Index,
            ..Default::default()
        },
        before,
    );
    rw.ssa().result(c, 0)
}

/// 界的 SSA 值，静态的就新建常量（MLIR 的 `getValueOrCreateConstantIndexOp`）
pub(super) fn bound_value(rw: &mut Rewriter<'_, '_>, b: Bound, before: OpId) -> ValueId {
    match b {
        Bound::Value(v) => v,
        Bound::Index(k) => index_constant(rw, k, before),
    }
}

/// 有符号循环的静态迭代次数
pub(super) fn trips(rw: &Rewriter<'_, '_>, lb: Bound, ub: Bound, step: Bound) -> Option<u128> {
    let konst = |v: ValueId| rw.constant(v);
    trip_count(rw.ssa(), &konst, lb, ub, step, true)
}

/// 有秩 tensor 类型的形状（动态维为 [`DYNAMIC`]）
pub(super) fn tensor_shape(t: &Type<'_>) -> Option<Vec<i64>> {
    let s = t.shaped()?;
    if s.kind != mlircontext::ShapedKind::Tensor {
        return None;
    }
    Some(s.shape.as_ref()?.iter().map(i64::from).collect())
}

/// 与 `t` 元素类型、编码相同、形状为 `shape` 的有秩 tensor 类型
pub(super) fn tensor_like(t: &Type<'static>, shape: &[i64], keep_encoding: bool) -> Option<Type<'static>> {
    let s = t.shaped()?;
    let mut n = Type::tensor(shape, (*s.elem).clone());
    if keep_encoding && let Type::Shaped(ns) = &mut n {
        ns.extras = s.extras.clone();
    }
    Some(n)
}

/// `target` 是不丢 `source` 里静态信息的有秩 tensor 类型（MLIR 的 `tensor::preservesStaticInformation`）
pub(super) fn preserves_static_information(source: &Type<'_>, target: &Type<'_>) -> bool {
    let (Some(a), Some(b)) = (source.shaped(), target.shaped()) else { return false };
    let (Some(sa), Some(sb)) = (tensor_shape(source), tensor_shape(target)) else { return false };
    a.elem == b.elem && sa.len() == sb.len() && a.extras == b.extras && sa.iter().zip(&sb).all(|(&x, &y)| x == DYNAMIC || y != DYNAMIC)
}
