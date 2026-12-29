//! 预处理规则：contract 规整成 gemm 的标准下标形式，转置并进 `transfer_read`

use alloc::vec::Vec;

use mlircontext::{Attr, AttrData, OpId, Ty, TypeData, ValueId};
use mlirformat::{AffineExpr, AffineMap};
use mlirformat::dialects::{arith, vector};

use super::{K, M, N, fixed_dims, is_gemm, maps, mnk, perm_map};
use crate::{Rewriter, Rule};

fn transpose(rw: &mut Rewriter<'_, '_>, v: ValueId, before: OpId) -> ValueId {
    let t = rw.ty_of(v);
    let d = fixed_dims(&t).unwrap_or_default();
    let shape: Vec<i64> = d.iter().rev().copied().collect();
    let result = Type::vector(&shape, &[], t.element_type().owned());
    rw.create_value(&vector::TransposeOp { vector: v, permutation: Attribute::dense_i64(&[1, 0]), result: rw.ssa().cfg().interners().legacy_ty(&result), ..Default::default() }, before)
}

fn maps_attr(ms: &[AffineMap]) -> Attr {
    AttrData::Array(ms.iter().map(Attribute::from).collect())
}

/// 换成 `(m,k)(k,n)(m,n)`（MLIR `PrepareContractToGPUMMA`）
pub(super) struct ContractToMma;

impl<'a> Rule<'a> for ContractToMma {
    type Root = vector::ContractionOp;

    fn rewrite(&self, c: &vector::ContractionOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let (mut lhs, mut rhs) = (c.lhs, c.rhs);
        if !is_gemm(c) {
            return false;
        }
        let Some(ms) = maps(c) else { return false };
        let is = |r: [[u32; 2]; 3]| ms == mnk(&r);
        let canon = [[M, K], [K, N], [M, N]];
        if is(canon) {
            return false;
        }
        if is([[M, K], [N, K], [M, N]]) {
            rhs = transpose(rw, rhs, op);
        } else if is([[K, M], [K, N], [M, N]]) {
            lhs = transpose(rw, lhs, op);
        } else if is([[K, M], [N, K], [M, N]]) {
            rhs = transpose(rw, rhs, op);
            lhs = transpose(rw, lhs, op);
        } else if is([[M, K], [K, N], [N, M]]) {
            core::mem::swap(&mut rhs, &mut lhs);
            rhs = transpose(rw, rhs, op);
            lhs = transpose(rw, lhs, op);
        } else if is([[M, K], [N, K], [N, M]]) {
            core::mem::swap(&mut rhs, &mut lhs);
            rhs = transpose(rw, rhs, op);
        } else if is([[K, M], [K, N], [N, M]]) {
            core::mem::swap(&mut lhs, &mut rhs);
            lhs = transpose(rw, lhs, op);
        } else if is([[K, M], [N, K], [N, M]]) {
            core::mem::swap(&mut lhs, &mut rhs);
        } else {
            return false;
        }
        rw.replace_with(op, &vector::ContractionOp { lhs, rhs, indexing_maps: maps_attr(&mnk(&canon)), ..c.clone() })
    }
}

/// 转置一个矩阵；`extsi` / `extui` 的先转置源再扩展
fn transpose_ext(rw: &mut Rewriter<'_, '_>, v: ValueId, before: OpId) -> ValueId {
    let ssa = rw.ssa();
    if let Some(e) = ssa.value(v).defining::<arith::ExtSI>() {
        let t = transpose(rw, e.input, before);
        let out = Type::vector(&fixed_dims(rw.ty_of(t)).unwrap_or_default(), &[], rw.ssa().cfg().interners().legacy_type(e.out).element_type().owned());
        return rw.create_value(&arith::ExtSI { input: t, out: rw.ssa().cfg().interners().legacy_ty(&out), ..Default::default() }, before);
    }
    if let Some(e) = ssa.value(v).defining::<arith::ExtUI>() {
        let t = transpose(rw, e.input, before);
        let out = Type::vector(&fixed_dims(rw.ty_of(t)).unwrap_or_default(), &[], rw.ssa().cfg().interners().legacy_type(e.out).element_type().owned());
        return rw.create_value(&arith::ExtUI { input: t, out: rw.ssa().cfg().interners().legacy_ty(&out), ..Default::default() }, before);
    }
    transpose(rw, v, before)
}

/// 换成 `(m,k)(n,k)(m,n)`（MLIR `CanonicalizeContractMatmulToMMT`）
pub(super) struct MatmulToMmt;

impl<'a> Rule<'a> for MatmulToMmt {
    type Root = vector::ContractionOp;

    fn rewrite(&self, c: &vector::ContractionOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let (mut lhs, mut rhs) = (c.lhs, c.rhs);
        if super::iterators(&c.iterator_types).len() != 3 || !is_gemm(c) {
            return false;
        }
        let Some(ms) = maps(c) else { return false };
        let is = |r: [[u32; 2]; 3]| ms == mnk(&r);
        let canon = [[M, K], [N, K], [M, N]];
        if is(canon) {
            return false;
        }
        if is([[M, K], [K, N], [M, N]]) {
            rhs = transpose_ext(rw, rhs, op);
        } else if is([[K, M], [N, K], [M, N]]) {
            lhs = transpose_ext(rw, lhs, op);
        } else if is([[K, M], [K, N], [M, N]]) {
            rhs = transpose_ext(rw, rhs, op);
            lhs = transpose_ext(rw, lhs, op);
        } else if is([[K, M], [K, N], [N, M]]) {
            core::mem::swap(&mut rhs, &mut lhs);
            rhs = transpose_ext(rw, rhs, op);
            lhs = transpose_ext(rw, lhs, op);
        } else if is([[K, M], [N, K], [N, M]]) {
            core::mem::swap(&mut rhs, &mut lhs);
            rhs = transpose_ext(rw, rhs, op);
        } else if is([[M, K], [K, N], [N, M]]) {
            core::mem::swap(&mut lhs, &mut rhs);
            lhs = transpose_ext(rw, lhs, op);
        } else if is([[M, K], [N, K], [N, M]]) {
            core::mem::swap(&mut lhs, &mut rhs);
        } else {
            return false;
        }
        rw.replace_with(op, &vector::ContractionOp { lhs, rhs, indexing_maps: maps_attr(&mnk(&canon)), ..c.clone() })
    }
}

/// `transpose`（可隔一层 `extsi` / `extui` / `extf`）并进 `transfer_read` 的置换图（MLIR `CombineTransferReadOpTranspose`）
pub(super) struct FoldTransposeIntoRead;

impl<'a> Rule<'a> for FoldTransposeIntoRead {
    type Root = vector::TransposeOp;

    fn rewrite(&self, t: &vector::TransposeOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ssa = rw.ssa();
        let mut source = t.vector;
        let mut result_ty = t.result.clone();
        let def = ssa.value(source).defining_op();
        let ext = def.and_then(|d| {
            let r = ssa.op(d);
            if let Some(e) = r.get::<arith::ExtSI>() {
                Some((0u8, e.input))
            } else if let Some(e) = r.get::<arith::ExtUI>() {
                Some((1, e.input))
            } else {
                r.get::<arith::ExtF>().map(|e| (2, e.input))
            }
        });
        if let Some((_, input)) = ext {
            source = input;
            result_ty = rw.ssa().cfg().interners().legacy_ty(&Type::vector(&fixed_dims(rw.ssa().cfg().interners().legacy_type(t.result)).unwrap_or_default(), &[], rw.ty_of(source).element_type().owned()));
        }
        let Some(read) = rw.ssa().value(source).defining::<vector::TransferReadOp>() else { return false };
        let Some(map) = perm_map(&read.permutation_map) else { return false };
        if map.results.is_empty() || !read.mask.is_empty() || map.has_out_of_bounds_dim(&read.in_bounds) {
            return false;
        }
        let Some(perm) = t.permutation.ints() else { return false };
        let pm = AffineMap { dims: perm.len() as u32, syms: 0, results: perm.iter().map(|&p| AffineExpr::Dim(p as u32)).collect() };
        let new_map = pm.compose(&map);
        let vector_ty = result_ty;
        let mut v = rw.create_value(&vector::TransferReadOp { vector: vector_ty, permutation_map: Attribute::from(&new_map), ..read.clone() }, op);
        match ext {
            Some((0, _)) => v = rw.create_value(&arith::ExtSI { input: v, out: t.result, ..Default::default() }, op),
            Some((1, _)) => v = rw.create_value(&arith::ExtUI { input: v, out: t.result, ..Default::default() }, op),
            Some(_) => v = rw.create_value(&arith::ExtF { input: v, out: t.result, ..Default::default() }, op),
            None => {}
        }
        rw.replace(op, &[v]);
        true
    }
}
