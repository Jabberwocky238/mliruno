//! 本目录各 pass 共用的小工具：混写的偏移（MLIR `OpFoldResult`）、index 常量与加法、定长向量的形状、分块起点。

use alloc::vec;
use alloc::vec::Vec;

use mlircontext::{Attribute, Dim, OpId, ShapedType, Ty, Type, ValueId, VectorType};
use mlirformat::dialects::arith;

use crate::Rewriter;

const DYNAMIC: i64 = Dim::DYNAMIC;

/// 静态值或 SSA 值（MLIR `OpFoldResult`）
#[derive(Clone, Copy)]
pub(super) enum Ofr {
    C(i64),
    V(ValueId),
}

/// 静态数组与动态值合成混写的一组（`DYNAMIC` 处依次取动态值）
pub(super) fn mixed(statics: &[i64], dynamic: &[ValueId]) -> Vec<Ofr> {
    let mut d = dynamic.iter();
    statics.iter().map(|&s| if s == DYNAMIC { d.next().map_or(Ofr::C(s), |&v| Ofr::V(v)) } else { Ofr::C(s) }).collect()
}

pub(super) fn split_mixed(xs: &[Ofr]) -> (Vec<ValueId>, Attribute<'static>) {
    let dynamic = xs.iter().filter_map(|x| if let Ofr::V(v) = x { Some(*v) } else { None }).collect();
    let statics: Vec<i64> = xs.iter().map(|x| if let Ofr::C(k) = x { *k } else { DYNAMIC }).collect();
    (dynamic, Attribute::dense_i64(&statics))
}

pub(super) fn index(rw: &mut Rewriter<'_, '_>, k: i64, before: OpId) -> ValueId {
    rw.create_value(&arith::Constant { value: Attribute::integer(i128::from(k), Type::Index), result: Type::Index, ..Default::default() }, before)
}

pub(super) fn value_of(rw: &mut Rewriter<'_, '_>, x: Ofr, before: OpId) -> ValueId {
    match x {
        Ofr::C(k) => index(rw, k, before),
        Ofr::V(v) => v,
    }
}

pub(super) fn addi(rw: &mut Rewriter<'_, '_>, lhs: ValueId, rhs: ValueId, before: OpId) -> ValueId {
    rw.create_value(&arith::AddI { lhs, rhs, result: Ty::INDEX, ..Default::default() }, before)
}

/// 定长向量的各维；有可伸缩维时为 `None`
pub(super) fn fixed_dims(ty: &Type<'_>) -> Option<Vec<i64>> {
    let s = VectorType::try_from(ty).ok()?.shaped();
    let dims = s.shape.as_ref()?;
    if dims.iter().any(|d| matches!(d, Dim::Scalable(_))) {
        return None;
    }
    Some(dims.iter().map(i64::from).collect())
}

/// 各块的起点（行主序，MLIR `StaticTileOffsetRange`）
pub(super) fn tile_offsets(shape: &[i64], tile: &[i64]) -> Vec<Vec<i64>> {
    let counts: Vec<i64> = shape.iter().zip(tile).map(|(s, t)| s / t).collect();
    let total: i64 = counts.iter().product();
    (0..total)
        .map(|mut k| {
            let mut off = vec![0; shape.len()];
            for d in (0..shape.len()).rev() {
                off[d] = (k % counts[d]) * tile[d];
                k /= counts[d];
            }
            off
        })
        .collect()
}
