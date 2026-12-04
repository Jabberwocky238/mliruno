//! VectorContractBF16ToFMA.cpp: a bf16 contraction as broadcasts and conversions of its memory
//! to f32, and FMAs

use alloc::vec;
use alloc::vec::Vec;

use mlirformat::interfaces::types::Ofr;
use mlirformat::{vector, x86};
use mlirformat::{Attribute, FloatKind, Type};

use super::{in_vnni_layout, indexing_maps, is_bf16, is_f32, kind_is_add, non_unit, shuffle_after_read, shuffle_before_write, vdims, vty, Rw};
use crate::patterns::slice::{ofr_subview_type, subview};
use crate::{Body, MemrefLayout, OpId, ValueId};

/// populateVectorContractBF16ToFMAPatterns
pub struct VectorContractBf16ToFma;

impl VectorContractBf16ToFma {
    /// The memref and indices of the `vector.transfer_read` or `vector.load` defining `v`
    fn read_of(b: &Body<'_>, v: ValueId) -> Option<(ValueId, Vec<ValueId>)> {
        let d = b.def_op(v)?;
        if let Some(r) = b[d].typed::<vector::TransferReadOp>() {
            return Some((r.base, r.indices.clone()));
        }
        b[d].typed::<vector::LoadOp>().map(|l| (l.base, l.indices.clone()))
    }

    /// MemRefType::getNumContiguousTrailingDims
    fn contiguous_trailing_dims(t: &Type<'_>) -> usize {
        let Type::Shaped(s) = t else { return 0 };
        let Some(shape) = s.dims() else { return 0 };
        let n = shape.len();
        if s.identity_layout() {
            return n;
        }
        let Some((strides, _)) = s.strides_and_offset() else { return 0 };
        let mut product = 1i64;
        for i in (0..n).rev() {
            if shape[i] == 1 {
                continue;
            }
            if strides[i] != product {
                return n - i - 1;
            }
            if shape[i] == mlirformat::Dim::DYNAMIC {
                return n - i;
            }
            product *= shape[i];
        }
        n
    }

    /// validateVectorContractOperands
    fn valid_operand(b: &Body<'_>, v: ValueId, vnni: bool) -> bool {
        let Some(d) = b.def_op(v) else { return false };
        if let Some(r) = b[d].typed::<vector::TransferReadOp>() {
            if matches!(&r.in_bounds, Attribute::Array(a) if a.iter().any(|x| !matches!(x, Attribute::Bool(true)))) {
                return false;
            }
            let Ok(map) = mlirformat::AffineMap::try_from(&r.permutation_map) else { return false };
            let n = map.results.len() as u32;
            let minor = map.syms == 0 && n <= map.dims && map.results.iter().enumerate().all(|(i, e)| *e == mlirformat::AffineExpr::Dim(map.dims - n + i as u32));
            if !minor {
                return false;
            }
        }
        let Some((src, indices)) = Self::read_of(b, v) else { return false };
        let st = &b[src].ty;
        if !matches!(st, Type::Shaped(s) if s.kind == mlirformat::ShapedKind::MemRef) {
            return false;
        }
        let check = if vnni { 2 } else { 1 };
        if check > Self::contiguous_trailing_dims(st) {
            return false;
        }
        !(vnni && indices.last().and_then(|i| b.const_index(*i)) != Some(0))
    }

    /// getSubviewFromVectorInput: views of the memory the operand `v` is read from
    fn subviews<'a>(rw: &mut Rw<'_, 'a>, v: ValueId, non_unit_shape: &[i64], unit: bool, vnni: bool) -> Vec<ValueId> {
        let (src, indices) = Self::read_of(rw.body, v).expect("a read");
        let mut offsets: Vec<Ofr> = indices.iter().map(|i| Ofr::V(*i)).collect();
        let (mut mn_size, mut mn_idx) = (1i64, 0usize);
        if !unit && let Some((i, d)) = non_unit_shape.iter().enumerate().find(|(_, d)| **d != 1) {
            mn_size = *d;
            mn_idx = i;
        }
        let n = offsets.len();
        let strides = vec![Ofr::C(1); n];
        let src_shaped = match &rw.body[src].ty {
            Type::Shaped(s) => (**s).clone(),
            _ => unreachable!("validated a memref"),
        };
        let view = |rw: &mut Rw<'_, 'a>, offsets: &[Ofr], sizes: &[Ofr]| {
            let ty = ofr_subview_type(&src_shaped, offsets, sizes, &strides, &vec![false; n]).expect("a valid subview");
            let op = subview(rw.body, src, &[offsets.to_vec(), sizes.to_vec(), strides.clone()], ty);
            rw.put(op)
        };
        if !vnni {
            let mut sizes = vec![Ofr::C(1); n];
            if !unit {
                mn_size *= 2;
            }
            sizes[mn_idx] = Ofr::C(mn_size);
            return vec![view(rw, &offsets, &sizes)];
        }
        let vnni_size = if unit { 1 } else { 2 };
        let mut sizes = vec![Ofr::C(1); n - 1];
        sizes.push(Ofr::C(vnni_size));
        sizes[mn_idx] = Ofr::C(mn_size);
        if unit {
            offsets[n - 1] = Ofr::C(1);
        }
        let mut out = vec![view(rw, &offsets, &sizes)];
        if mn_size == 1 {
            offsets[n - 1] = Ofr::C(0);
            sizes[n - 1] = Ofr::C(1);
            out.push(view(rw, &offsets, &sizes));
        }
        out
    }
}

#[crate::patterns]
impl VectorContractBf16ToFma {
    /// A bf16 contraction as f32 FMAs of the elements its memory holds at even and odd indices
    #[rewrite(vector::ContractionOp)]
    fn contract_bf16_as_fmas<'a>(rw: &mut Rw<'_, 'a>, op: OpId, c: vector::ContractionOp<'a>) -> bool {
        if !kind_is_add(&c) {
            return false;
        }
        let lhs_ty = rw.body[c.lhs].ty.clone();
        let rhs_ty = rw.body[c.rhs].ty.clone();
        if !is_bf16(lhs_ty.element_type()) {
            return false;
        }
        let Some(maps) = indexing_maps(&c) else { return false };
        let vnni = in_vnni_layout(rw.body, op, &maps, Some(2));
        let acc_ty = rw.body[c.acc].ty.clone();
        let Some(acs) = vdims(&acc_ty) else { return false };
        if !is_f32(acc_ty.element_type()) {
            return false;
        }
        let na = non_unit(&acs);
        if na.len() != 1 {
            return false;
        }
        let (Some(ls), Some(rs)) = (vdims(&lhs_ty), vdims(&rhs_ty)) else { return false };
        let (nl, nr) = (non_unit(&ls), non_unit(&rs));
        let (nl1, nr1) = (nl.len().wrapping_sub(1), nr.len().wrapping_sub(1));
        if vnni && nl1 > 0 && nr1 > 0 {
            return false;
        }
        if vnni && nl1 != 1 && nr1 != 1 {
            return false;
        }
        if !vnni && !nl.is_empty() && !nr.is_empty() {
            return false;
        }
        if !vnni && nl.len() != 1 && nr.len() != 1 {
            return false;
        }
        let nd = na[0];
        if nd != 4 && nd != 8 {
            return false;
        }
        if !Self::valid_operand(rw.body, c.lhs, vnni) || !Self::valid_operand(rw.body, c.rhs, vnni) {
            return false;
        }
        let rhs_multi = if vnni { nr1 > 0 } else { !nr.is_empty() };
        let unit_src = if rhs_multi { c.lhs } else { c.rhs };
        let non_unit_src = if rhs_multi { c.rhs } else { c.lhs };
        let non_unit_shape = if rhs_multi { rs.clone() } else { ls.clone() };
        let mut pair = None;
        if !vnni {
            let mut next = rw.body.next_op(op);
            while let Some(n) = next {
                if rw.body[n].is::<vector::ContractionOp>() && rw.body.valid_contract_pair(op, n, rhs_multi, nd) {
                    pair = Some(n);
                    break;
                }
                next = rw.body.next_op(n);
            }
            let Some(p) = pair else { return false };
            let pc = rw.body[p].typed::<vector::ContractionOp>().expect("a contraction").clone();
            let (r0, r1) = (rw.body.trace_to_read(c.acc), rw.body.trace_to_read(pc.acc));
            let (w0, w1) = (rw.body.trace_to_write(rw.body[op].results[0]), rw.body.trace_to_write(rw.body[p].results[0]));
            let (Some(_), Some(r1)) = (r0, r1) else { return false };
            let (Some(w0), Some(_)) = (w0, w1) else { return false };
            if rw.body.before_in_block(op, r1) {
                return false;
            }
            if rw.body.before_in_block(w0, p) {
                return false;
            }
        }
        rw.set_before(op);
        let unit_view = Self::subviews(rw, unit_src, &non_unit_shape, true, vnni);
        let non_unit_view = Self::subviews(rw, non_unit_src, &non_unit_shape, false, vnni);
        let ae = acc_ty.element_type().clone();
        let mut cast_acc = rw.x86_cast(vty(&[nd], ae.clone()), c.acc);
        let dst = vty(&[nd], Type::Float(FloatKind::F32));
        let view_ty = |rw: &Rw<'_, 'a>, v: ValueId| rw.body[v].ty.clone();
        if let Some(p) = pair {
            let pc = rw.body[p].typed::<vector::ContractionOp>().expect("a contraction").clone();
            let r0 = rw.body.trace_to_read(c.acc).expect("checked");
            let r1 = rw.body.trace_to_read(pc.acc).expect("checked");
            let w0 = rw.body.trace_to_write(rw.body[op].results[0]).expect("checked");
            let w1 = rw.body.trace_to_write(rw.body[p].results[0]).expect("checked");
            if !shuffle_after_read(rw, r0, r1, nd, &acc_ty) {
                return false;
            }
            if !shuffle_before_write(rw, w0, w1, nd, &acc_ty) {
                return false;
            }
            rw.set_before(op);
            let acc = rw.body[op].typed::<vector::ContractionOp>().expect("still the contraction").acc;
            cast_acc = rw.x86_cast(vty(&[nd], ae.clone()), acc);
            let bcst = rw.put(x86::BcstToPackedF32Op { a: unit_view[0], a_ty: view_ty(rw, unit_view[0]), dst: dst.clone(), ..Default::default() });
            let even = rw.put(x86::CvtPackedEvenIndexedToF32Op { a: non_unit_view[0], a_ty: view_ty(rw, non_unit_view[0]), dst: dst.clone(), ..Default::default() });
            let fma = rw.put(vector::FMAOp { lhs: bcst, rhs: even, acc: cast_acc, result: dst.clone(), ..Default::default() });
            let r = rw.x86_cast(acc_ty.clone(), fma);
            rw.replace_op(op, &[r]);
            rw.set_before(p);
            let saved = rw.loc.clone();
            rw.loc = rw.body[p].loc();
            let pair_acc_ty = rw.body[pc.acc].ty.clone();
            let pacc = rw.body[p].typed::<vector::ContractionOp>().expect("still the pair").acc;
            let pcast = rw.x86_cast(vty(&[nd], pair_acc_ty.element_type().clone()), pacc);
            let odd = rw.put(x86::CvtPackedOddIndexedToF32Op { a: non_unit_view[0], a_ty: view_ty(rw, non_unit_view[0]), dst: dst.clone(), ..Default::default() });
            let ofma = rw.put(vector::FMAOp { lhs: bcst, rhs: odd, acc: pcast, result: dst, ..Default::default() });
            let pr = rw.x86_cast(pair_acc_ty, ofma);
            rw.loc = saved;
            rw.replace_op(p, &[pr]);
            return true;
        }
        let bodd = rw.put(x86::BcstToPackedF32Op { a: unit_view[0], a_ty: view_ty(rw, unit_view[0]), dst: dst.clone(), ..Default::default() });
        let odd = rw.put(x86::CvtPackedOddIndexedToF32Op { a: non_unit_view[0], a_ty: view_ty(rw, non_unit_view[0]), dst: dst.clone(), ..Default::default() });
        let ofma = rw.put(vector::FMAOp { lhs: bodd, rhs: odd, acc: cast_acc, result: dst.clone(), ..Default::default() });
        let beven = rw.put(x86::BcstToPackedF32Op { a: unit_view[1], a_ty: view_ty(rw, unit_view[1]), dst: dst.clone(), ..Default::default() });
        let even = rw.put(x86::CvtPackedEvenIndexedToF32Op { a: non_unit_view[0], a_ty: view_ty(rw, non_unit_view[0]), dst: dst.clone(), ..Default::default() });
        let fma = rw.put(vector::FMAOp { lhs: beven, rhs: even, acc: ofma, result: dst, ..Default::default() });
        let r = rw.x86_cast(acc_ty, fma);
        rw.replace_op(op, &[r]);
        true
    }
}
