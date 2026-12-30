//! 本目录各 pass 共用的小工具：混写的偏移（MLIR `OpFoldResult`）、index 常量与加法、定长向量的形状、分块起点。

use mlirformat::Shaped;
use crate::consts::IrBuild;
use alloc::vec::Vec;

use mlircontext::{At, OpId, Ty, ValueId};
use mlirformat::dialects::arith;

use crate::passes::affine_apply::Ofr;
use crate::Rewriter;

const DYNAMIC: i64 = Shaped::DYNAMIC;

/// 静态数组与动态值合成混写的一组（`DYNAMIC` 处依次取动态值）
pub(super) fn mixed(statics: &[i64], dynamic: &[ValueId]) -> Vec<Ofr> {
    let mut d = dynamic.iter();
    statics.iter().map(|&s| if s == DYNAMIC { d.next().map_or(Ofr::C(s), |&v| Ofr::V(v)) } else { Ofr::C(s) }).collect()
}

pub(super) fn index(rw: &mut Rewriter<'_, '_>, k: i64, before: OpId) -> ValueId {
    let ctx = rw.ctx();
    rw.index_const(ctx, k, At::Before(before))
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
