//! `vector.transfer_read`: its fold (upstream `TransferReadOp::fold`, in `_canonicalize.rs` with the other vector ops'); its canonicalization patterns (upstream `VectorOps.cpp`)

use alloc::vec;
use alloc::vec::Vec;
use mlircontext::{Attribute, Contains, OpId, ShapedKind, Type, ValueId, SSA};
use mlirformat::vector;

use super::_canonicalize::*;
use crate::rewrite::{Canonicalize, Fold, FoldResult, Operands, Pattern, Rewriter};

impl<'a, O: VectorRegistry<'a>> Fold<'a, O> for vector::TransferReadOp<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, c: Operands<'_, 'a>) -> FoldResult<'a> {
        Folder { b: ssa, op, c }.fold(VectorFold::TransferRead)
    }
}

impl<'a, O: VectorRegistry<'a>> Canonicalize<'a, O> for vector::TransferReadOp<'a> {
    type Patterns = (TransferReadAfterWriteToBroadcast, ());
}

// ---- canonicalization patterns ----

/// `TransferReadAfterWriteToBroadcast` (upstream's canonicalization pattern of the name)
pub struct TransferReadAfterWriteToBroadcast;

impl<'a, O: VectorRegistry<'a>> Pattern<'a, O> for TransferReadAfterWriteToBroadcast {
    const NAME: &'static str = "TransferReadAfterWriteToBroadcast";

    fn matches(op: &O) -> bool {
        Contains::<vector::TransferReadOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let Some(write) = b.def_of::<vector::TransferWriteOp<'a>>(b.operand(op, 0)) else { return false };
        let tensor = |v: ValueId| matches!(b.value_type(v), Type::Shaped(s) if s.kind == ShapedKind::Tensor);
        if !tensor(b.operand(op, 0)) || !tensor(b.operand(write, 1)) {
            return false;
        }
        if b.transfer_mask(op).is_some() || b.transfer_mask(write).is_some() || b.transfer_indices(op) != b.transfer_indices(write) || b.out_of_bounds(op) || b.out_of_bounds(write) {
            return false;
        }
        let (Some(rp), Some(wp)) = (b.perm(op), b.perm(write)) else { return false };
        let read_ty = b.result_ty(op);
        let written = b.operand(write, 0);
        let (Some((rshape, rscal)), Some((wshape, _))) = (vshape(&read_ty), vshape(b.value_type(written))) else { return false };
        let chunk = |p: &Perm, shape: &[i64]| {
            let mut c = vec![1i64; p.dims];
            for (r, n) in p.results.iter().zip(shape) {
                if let Some(d) = r {
                    c[*d] = *n;
                }
            }
            c
        };
        if chunk(&rp, &rshape) != chunk(&wp, &wshape) {
            return false;
        }
        let inv: Vec<Option<usize>> = (0..wp.dims).map(|t| wp.results.iter().position(|r| *r == Some(t))).collect();
        let composed: Vec<Option<usize>> = rp.results.iter().map(|r| r.and_then(|t| inv[t])).collect();
        if (0..wp.results.len()).any(|i| !composed.contains(&Some(i))) {
            return false;
        }
        let broadcast: Vec<usize> = composed.iter().enumerate().filter(|(_, c)| c.is_none()).map(|(i, _)| i).collect();
        let nb = broadcast.len();
        let mut inv_perm = broadcast.clone();
        inv_perm.resize(composed.len(), 0);
        for (i, c) in composed.iter().enumerate() {
            if let Some(d) = c {
                inv_perm[d + nb] = i;
            }
        }
        let shape: Vec<i64> = inv_perm.iter().map(|i| rshape[*i]).collect();
        let scal: Vec<bool> = inv_perm.iter().map(|i| rscal[*i]).collect();
        let mut perm = vec![0i64; inv_perm.len()];
        for (i, p) in inv_perm.iter().enumerate() {
            perm[*p] = i as i64;
        }
        let bty = Type::vector(&shape, &scal, read_ty.element_type().clone());
        rw.set_before(op);
        let bc = { let new__ = (vector::BroadcastOp { ..Default::default() }, vector::BroadcastOp::state(vector::BroadcastOpParts { source: written, source_ty: rw.ssa().value_type(written).clone(), vector: bty }, Vec::new(), None)); emit(rw, new__) };
        let bv = rw.ssa().result(bc, 0);
        { let new__ = (vector::TransposeOp { permutation: Attribute::dense_i64(&perm), ..Default::default() }, vector::TransposeOp::state(vector::TransposeOpParts { vector: bv, vector_ty: rw.ssa().value_type(bv).clone(), result: read_ty }, Vec::new(), None)); replace_by(rw, op, new__) };
        true
    }
}
