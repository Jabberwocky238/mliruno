//! `vector.transfer_read` / `transfer_write` → xegpu（MLIR `TransferReadLowering` / `TransferWriteLowering`）

use alloc::vec;
use alloc::vec::Vec;

use mlircontext::{Attr, AttrData, OpId, Ty, TypeData, ValueId};
use mlirformat::{AffineExpr, AffineMap, Shaped};
use mlirformat::dialects::{arith, vector, xegpu};

use super::{as_ofr, block_io, chip, index_ptr, mem_desc, memref_meta, nd_desc, shared_memory, split_mixed, store_load_ok, tensor_desc, to_target_rank};
use crate::{Rewriter, Rule};

/// 次恒等：结果是最内的几维、按顺序
fn minor_identity(map: &AffineMap) -> bool {
    let (n, k) = (map.dims as usize, map.results.len());
    k <= n && map.results.iter().enumerate().all(|(i, e)| matches!(e, AffineExpr::Dim(d) if *d as usize == n - k + i))
}

/// MLIR `transferPreconditions`
fn preconditions(base_ty: Ty, vec_ty: Ty, mask: &[ValueId], map: &AffineMap, oob: bool) -> bool {
    if !mask.is_empty() {
        return false;
    }
    let Ok(m) = Shaped::memref(base_ty) else { return false };
    let Some((strides, _)) = m.strides_and_offset() else { return false };
    if strides.last() != Some(&1) {
        return false;
    }
    let rank = vec_ty.dims().map_or(0, |d| d.len());
    if rank == 0 || (oob && rank < 2) || !map.is_projected_permutation() {
        return false;
    }
    let n = map.dims as usize;
    map.results.iter().rev().take(rank).all(|e| matches!(e, AffineExpr::Dim(d) if *d as usize >= n.saturating_sub(rank)))
}

/// 逆置换后的步长：结果维 j 取原步长的 perm[j]（MLIR `adjustStridesForPermutation`）
fn permute_strides(map: &AffineMap, strides: &[ValueId]) -> Vec<ValueId> {
    let (n, k) = (map.dims as usize, map.results.len());
    // inverseAndBroadcastProjectedPermutation：k 个输入、n 个结果
    let mut inv: Vec<Option<usize>> = vec![None; n];
    for (i, e) in map.results.iter().enumerate() {
        if let AffineExpr::Dim(d) = e {
            inv[*d as usize] = Some(i);
        }
    }
    // isPermutationOfMinorIdentityWithBroadcasting
    let lead = n.saturating_sub(k);
    let mut perm = vec![0usize; n];
    let mut found = vec![false; n.max(k)];
    let mut broadcast = Vec::new();
    for (j, x) in inv.iter().enumerate() {
        match x {
            Some(i) => {
                perm[j] = i + lead;
                found[i + lead] = true;
            }
            None => broadcast.push(j),
        }
    }
    let mut pos = 0;
    for j in broadcast {
        while pos < found.len() && found[pos] {
            pos += 1;
        }
        perm[j] = pos;
        pos += 1;
    }
    perm.iter().map(|&p| strides[p]).collect()
}

/// 逐元素偏移向量（MLIR `computeOffsets(VectorTransferOpInterface ..)`）
fn transfer_offsets(rw: &mut Rewriter<'_, '_>, map: &AffineMap, vshape: &[i64], indices: &[ValueId], strides: &[ValueId], base: ValueId, before: OpId) -> ValueId {
    let steps: Vec<ValueId> = vshape.iter().map(|&d| { let result = rw.ssa().cfg().interners().legacy_ty(&Type::vector(&[d], &[], Ty::INDEX)); rw.create_value(&vector::StepOp { result, ..Default::default() }, before) }).collect();
    let permuted = permute_strides(map, strides);
    let (mrank, vrank) = (permuted.len(), vshape.len());
    let mut mul = Vec::new();
    for i in 0..vrank {
        let s = permuted[mrank - vrank + i];
        let vt = Type::vector(&[vshape[i]], &[], Ty::INDEX);
        let vector_ty = rw.ssa().cfg().interners().legacy_ty(&vt);
        let b = rw.create_value(&vector::BroadcastOp { source: s, vector: vector_ty, ..Default::default() }, before);
        mul.push(rw.create_value(&arith::MulI { lhs: steps[i], rhs: b, result: vector_ty, ..Default::default() }, before));
    }
    let full = Type::vector(vshape, &[], Ty::INDEX);
    let mut bcast = Vec::new();
    for i in 0..vrank {
        let mut sh = vec![1; vrank];
        sh[i] = vshape[i];
        let result_ty = rw.ssa().cfg().interners().legacy_ty(&Type::vector(&sh, &[], Ty::INDEX));
        let c = rw.create_value(&vector::ShapeCastOp { source: mul[i], result: result_ty, ..Default::default() }, before);
        bcast.push(rw.create_value(&vector::BroadcastOp { source: c, vector: rw.ssa().cfg().interners().legacy_ty(&full), ..Default::default() }, before));
    }
    let mut local = bcast[0];
    for &b in &bcast[1..] {
        local = rw.create_value(&arith::AddI { lhs: local, rhs: b, result: rw.ssa().cfg().interners().legacy_ty(&full), ..Default::default() }, before);
    }
    let mut base = base;
    for (i, &ix) in indices.iter().enumerate() {
        let c = rw.create_value(&arith::MulI { lhs: ix, rhs: strides[i], result: Ty::INDEX, ..Default::default() }, before);
        base = rw.create_value(&arith::AddI { lhs: base, rhs: c, result: Ty::INDEX, ..Default::default() }, before);
    }
    let vector_ty = rw.ssa().cfg().interners().legacy_ty(&full);
    let b = rw.create_value(&vector::BroadcastOp { source: base, vector: vector_ty, ..Default::default() }, before);
    rw.create_value(&arith::AddI { lhs: b, rhs: local, result: vector_ty, ..Default::default() }, before)
}

/// 全真掩码 `vector.constant_mask`
fn full_mask(rw: &mut Rewriter<'_, '_>, vshape: &[i64], before: OpId) -> ValueId {
    rw.create_value(&vector::ConstantMaskOp { mask_dim_sizes: Attribute::dense_i64(vshape), result: rw.ssa().cfg().interners().legacy_ty(&Type::vector(vshape, &[], Ty::I1)), ..Default::default() }, before)
}

/// 0 常量（MLIR `isZeroConstant`）
fn zero_constant(rw: &Rewriter<'_, '_>, v: ValueId) -> bool {
    let Some(c) = rw.ssa().value(v).defining::<arith::Constant>() else { return false };
    match &c.value {
        AttrData::Int { .. } => c.value.as_i64() == Some(0),
        AttrData::Float { .. } => c.value.float_at(rw.ssa().cfg().interners().legacy_type(c.result)).is_some_and(|f| f.is_zero()),
        _ => false,
    }
}

pub(super) struct TransferReadLowering;

impl<'a> Rule<'a> for TransferReadLowering {
    type Root = vector::TransferReadOp;

    fn rewrite(&self, r: &vector::TransferReadOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Ok(map) = AffineMap::try_from(&r.permutation_map) else { return false };
        let oob = map.has_out_of_bounds_dim(&r.in_bounds);
        let mem_ty = rw.ty_of(r.base);
        if !preconditions(&mem_ty, rw.ssa().cfg().interners().legacy_type(r.vector), &r.mask, &map, oob) {
            return false;
        }
        let Some(vshape) = rw.ssa().cfg().interners().legacy_type(r.vector).dims() else { return false };
        let elem = rw.ssa().cfg().interners().legacy_type(r.vector).element_type().clone();
        if shared_memory(&mem_ty) {
            if !(vshape.len() == 1 || vshape.len() == 2) || !minor_identity(&map) || oob {
                return false;
            }
            let Some(mshape) = mem_ty.dims() else { return false };
            let mem_desc_ty = rw.ssa().cfg().interners().legacy_ty(&mem_desc(&mshape, mem_ty.element_type()));
            let md = rw.create_value(&xegpu::CreateMemDescOp { source: r.base, mem_desc: mem_desc_ty, ..Default::default() }, op);
            let offs: Vec<_> = r.indices.iter().map(|&v| as_ofr(rw, v)).collect();
            let (offsets, const_offsets) = split_mixed(&offs);
            let res_ty = r.vector;
            let v = rw.create_value(&xegpu::LoadMatrixOp { mem_desc: md, offsets, const_offsets, res: res_ty, ..Default::default() }, op);
            rw.replace(op, &[v]);
            return true;
        }
        let c = chip(rw.ssa(), op);
        if !block_io(c.as_deref()) || vshape.len() > 2 {
            if oob {
                return false;
            }
            return scattered_load(rw, r, &map, &vshape, op);
        }
        if vshape.len() == 1 && !oob {
            return scattered_load(rw, r, &map, &vshape, op);
        }
        if !store_load_ok(rw.ssa().cfg().interners().legacy_type(r.vector), &mem_ty) || (oob && !zero_constant(rw, r.padding)) {
            return false;
        }
        let n = map.dims;
        let transpose = map.results.len() == 2 && n >= 2 && map.results[0] == AffineExpr::Dim(n - 1) && map.results[1] == AffineExpr::Dim(n - 2);
        let mut desc_shape = vshape.clone();
        let mut loaded = r.vector.clone();
        if transpose {
            let k = desc_shape.len();
            desc_shape.swap(k - 1, k - 2);
            loaded = rw.ssa().cfg().interners().legacy_ty(&Type::vector(&desc_shape, &[], elem.clone()));
        }
        let desc = tensor_desc(&desc_shape, &elem, oob);
        let offs: Vec<_> = r.indices.iter().map(|&v| as_ofr(rw, v)).collect();
        let Some((src, offs)) = to_target_rank(rw, r.base, offs, vshape.len(), op) else { return false };
        let Some(d) = nd_desc(rw, desc, src, op) else { return false };
        let (offsets, const_offsets) = split_mixed(&offs);
        let value_ty = loaded;
        let mut v = rw.create_value(&xegpu::LoadNdOp { tensor_desc: d, offsets, const_offsets, value: value_ty, ..Default::default() }, op);
        if transpose {
            let k = map.results.len() as i64;
            let perm: Vec<i64> = (0..k).rev().collect();
            v = rw.create_value(&vector::TransposeOp { vector: v, permutation: Attribute::dense_i64(&perm), result: r.vector, ..Default::default() }, op);
        }
        rw.replace(op, &[v]);
        true
    }
}

fn scattered_load(rw: &mut Rewriter<'_, '_>, r: &vector::TransferReadOp, map: &AffineMap, vshape: &[i64], op: OpId) -> bool {
    let Some((strides, base)) = memref_meta(rw, r.base, op) else { return false };
    let offsets = transfer_offsets(rw, map, vshape, &r.indices, &strides, base, op);
    let ptr = index_ptr(rw, r.base, op);
    let mask = full_mask(rw, vshape, op);
    let value_ty = r.vector;
    let v = rw.create_value(&xegpu::LoadGatherOp { source: ptr, offsets, mask, value: value_ty, ..Default::default() }, op);
    rw.replace(op, &[v]);
    true
}

pub(super) struct TransferWriteLowering;

impl<'a> Rule<'a> for TransferWriteLowering {
    type Root = vector::TransferWriteOp;

    fn rewrite(&self, w: &vector::TransferWriteOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        // 只处理 memref（无结果）
        if !w.result.is_empty() {
            return false;
        }
        let Ok(map) = AffineMap::try_from(&w.permutation_map) else { return false };
        let oob = map.has_out_of_bounds_dim(&w.in_bounds);
        let mem_ty = rw.ty_of(w.base);
        let vec_ty = rw.ty_of(w.value_to_store);
        if !preconditions(&mem_ty, &vec_ty, &w.mask, &map, oob) {
            return false;
        }
        let Some(vshape) = vec_ty.dims() else { return false };
        if shared_memory(&mem_ty) {
            if !(vshape.len() == 1 || vshape.len() == 2) {
                return false;
            }
            let Some(mshape) = mem_ty.dims() else { return false };
            let mem_desc_ty = rw.ssa().cfg().interners().legacy_ty(&mem_desc(&mshape, mem_ty.element_type()));
            let md = rw.create_value(&xegpu::CreateMemDescOp { source: w.base, mem_desc: mem_desc_ty, ..Default::default() }, op);
            let offs: Vec<_> = w.indices.iter().map(|&v| as_ofr(rw, v)).collect();
            let (offsets, const_offsets) = split_mixed(&offs);
            rw.create(&xegpu::StoreMatrixOp { data: w.value_to_store, mem_desc: md, offsets, const_offsets, ..Default::default() }, op);
            rw.erase(op);
            return true;
        }
        let c = chip(rw.ssa(), op);
        if !block_io(c.as_deref()) || vshape.len() > 2 {
            if oob {
                return false;
            }
            let Some((strides, base)) = memref_meta(rw, w.base, op) else { return false };
            let offsets = transfer_offsets(rw, &map, &vshape, &w.indices, &strides, base, op);
            let ptr = index_ptr(rw, w.base, op);
            let mask = full_mask(rw, &vshape, op);
            rw.create(&xegpu::StoreScatterOp { value: w.value_to_store, dest: ptr, offsets, mask, ..Default::default() }, op);
            rw.erase(op);
            return true;
        }
        if !store_load_ok(&vec_ty, &mem_ty) || !minor_identity(&map) {
            return false;
        }
        let offs: Vec<_> = w.indices.iter().map(|&v| as_ofr(rw, v)).collect();
        let Some((src, offs)) = to_target_rank(rw, w.base, offs, vshape.len(), op) else { return false };
        let desc = tensor_desc(&vshape, vec_ty.element_type(), oob);
        let Some(d) = nd_desc(rw, desc, src, op) else { return false };
        let (offsets, const_offsets) = split_mixed(&offs);
        rw.create(&xegpu::StoreNdOp { value: w.value_to_store, tensor_desc: d, offsets, const_offsets, ..Default::default() }, op);
        rw.erase(op);
        true
    }
}

