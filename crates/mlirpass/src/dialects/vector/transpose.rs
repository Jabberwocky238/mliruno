//! `vector.transpose`: its fold (upstream `TransposeOp::fold`, in `_canonicalize.rs` with the other vector ops'); its canonicalization patterns (upstream `VectorOps.cpp`)

use alloc::vec;
use alloc::vec::Vec;
use mlircontext::{Attribute, Contains, OpId, Type, ValueId, SSA};
use mlirformat::vector;

use super::_canonicalize::*;
use crate::rewrite::{Canonicalize, Fold, FoldResult, Operands, Pattern, Rewriter};

impl<'a, O: VectorRegistry<'a>> Fold<'a, O> for vector::TransposeOp<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, c: Operands<'_, 'a>) -> FoldResult<'a> {
        Folder { b: ssa, op, c }.fold(VectorFold::Transpose)
    }
}

impl<'a, O: VectorRegistry<'a>> Canonicalize<'a, O> for vector::TransposeOp<'a> {
    type Patterns = (FoldTransposeCreateMask, (FoldTransposeShapeCast, (TransposeFolder, (FoldTransposeSplat, (FoldTransposeFromElements, (FoldTransposeBroadcast, ()))))));
}

// ---- canonicalization patterns ----

/// `FoldTransposeCreateMask` (upstream's canonicalization pattern of the name)
pub struct FoldTransposeCreateMask;

impl<'a, O: VectorRegistry<'a>> Pattern<'a, O> for FoldTransposeCreateMask {
    const NAME: &'static str = "FoldTransposeCreateMask";

    fn matches(op: &O) -> bool {
        Contains::<vector::TransposeOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let src = b.operand(op, 0);
        let perm = b.dense_array(op, "permutation");
        let rt = b.result_ty(op);
        if let Some(cm) = b.def_of::<vector::CreateMaskOp<'a>>(src) {
            let ops: Vec<ValueId> = perm.iter().map(|p| b.operands(cm).to_vec()[*p as usize]).collect();
            { let o_: &[ValueId] = &ops; replace_by(rw, op, (vector::CreateMaskOp { ..Default::default() }, vector::CreateMaskOp::state(vector::CreateMaskOpParts { mask_dim_sizes: o_[0..].to_vec(), mask_dim_sizes_ty: Type::Index, result: rt }, Vec::new(), None))) };
            return true;
        }
        let Some(cm) = b.def_of::<vector::ConstantMaskOp<'a>>(src) else { return false };
        let dims = b.dense_array(cm, "mask_dim_sizes");
        let new: Vec<i64> = perm.iter().map(|p| dims[*p as usize]).collect();
        replace_by(rw, op, (vector::ConstantMaskOp { mask_dim_sizes: Attribute::dense_i64(&new), ..Default::default() }, vector::ConstantMaskOp::state(vector::ConstantMaskOpParts { result: rt }, Vec::new(), None)));
        true
    }
}

/// `FoldTransposeShapeCast` (upstream's canonicalization pattern of the name)
pub struct FoldTransposeShapeCast;

impl<'a, O: VectorRegistry<'a>> Pattern<'a, O> for FoldTransposeShapeCast {
    const NAME: &'static str = "FoldTransposeShapeCast";

    fn matches(op: &O) -> bool {
        Contains::<vector::TransposeOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let Some(sc) = b.def_of::<vector::ShapeCastOp<'a>>(b.operand(op, 0)) else { return false };
        if !b.order_preserving(op) {
            return false;
        }
        let (s, rt) = (b.operand(sc, 0), b.result_ty(op));
        replace_shape_cast(rw, op, s, rt)
    }
}

/// `TransposeFolder` (upstream's canonicalization pattern of the name)
pub struct TransposeFolder;

impl<'a, O: VectorRegistry<'a>> Pattern<'a, O> for TransposeFolder {
    const NAME: &'static str = "TransposeFolder";

    fn matches(op: &O) -> bool {
        Contains::<vector::TransposeOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let Some(parent) = b.def_of::<vector::TransposeOp<'a>>(b.operand(op, 0)) else { return false };
        let (p1, p2) = (b.dense_array(parent, "permutation"), b.dense_array(op, "permutation"));
        let perm: Vec<i64> = p2.iter().map(|i| p1[*i as usize]).collect();
        let (s, rt) = (b.operand(parent, 0), b.result_ty(op));
        { let new__ = (vector::TransposeOp { permutation: Attribute::dense_i64(&perm), ..Default::default() }, vector::TransposeOp::state(vector::TransposeOpParts { vector: s, vector_ty: rw.ssa().value_type(s).clone(), result: rt }, Vec::new(), None)); replace_by(rw, op, new__) };
        true
    }
}

/// `FoldTransposeSplat` (upstream's canonicalization pattern of the name)
pub struct FoldTransposeSplat;

impl<'a, O: VectorRegistry<'a>> Pattern<'a, O> for FoldTransposeSplat {
    const NAME: &'static str = "FoldTransposeSplat";

    fn matches(op: &O) -> bool {
        Contains::<vector::TransposeOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let Some(s) = splat_source(b, b.operand(op, 0)) else { return false };
        let rt = b.result_ty(op);
        replace_broadcast(rw, op, s, rt)
    }
}

/// `FoldTransposeFromElements` (upstream's canonicalization pattern of the name)
pub struct FoldTransposeFromElements;

impl<'a, O: VectorRegistry<'a>> Pattern<'a, O> for FoldTransposeFromElements {
    const NAME: &'static str = "FoldTransposeFromElements";

    fn matches(op: &O) -> bool {
        Contains::<vector::TransposeOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let Some(fe) = b.def_of::<vector::FromElementsOp<'a>>(b.operand(op, 0)) else { return false };
        let (Some((ss, _)), rt) = (vshape(&b.result_ty(fe)), b.result_ty(op)) else { return false };
        let Some((ds, _)) = vshape(&rt) else { return false };
        let perm = b.dense_array(op, "permutation");
        let mut inv = vec![0usize; perm.len()];
        for (i, p) in perm.iter().enumerate() {
            inv[*p as usize] = i;
        }
        let (sst, dst) = (strides(&ss), strides(&ds));
        let old = b.operands(fe).to_vec();
        let n: i64 = ds.iter().product();
        let new: Vec<ValueId> = (0..n)
            .map(|lin| {
                let mut rest = lin;
                let di: Vec<i64> = dst.iter().map(|s| { let q = rest / s; rest %= s; q }).collect();
                let si: Vec<i64> = (0..ss.len()).map(|j| di[inv[j]]).collect();
                old[linearize(&si, &sst) as usize]
            })
            .collect();
        { let o_: &[ValueId] = &new; { let new__ = (vector::FromElementsOp { ..Default::default() }, vector::FromElementsOp::state(vector::FromElementsOpParts { elements: o_[0..].to_vec(), elements_ty: types(rw.ssa(), &o_[0..]), dest: rt }, Vec::new(), None)); replace_by(rw, op, new__) } };
        true
    }
}

/// `FoldTransposeBroadcast` (upstream's canonicalization pattern of the name)
pub struct FoldTransposeBroadcast;

impl<'a, O: VectorRegistry<'a>> Pattern<'a, O> for FoldTransposeBroadcast {
    const NAME: &'static str = "FoldTransposeBroadcast";

    fn matches(op: &O) -> bool {
        Contains::<vector::TransposeOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let Some(bc) = b.def_of::<vector::BroadcastOp<'a>>(b.operand(op, 0)) else { return false };
        let src = b.operand(bc, 0);
        let rt = b.result_ty(op);
        if let Some((is, _)) = vshape(b.value_type(src)) {
            let perm = b.dense_array(op, "permutation");
            let delta = vrank(&rt).unwrap_or(0) - is.len();
            let mut low = 0usize;
            for i in 0..is.len() {
                let end = is[i] != 1 || (i != 0 && is[i - 1] != 1);
                if end {
                    let high = i + delta;
                    if (low..high).any(|k| (perm[k] as usize) < low || perm[k] as usize >= high) {
                        return false;
                    }
                    low = high;
                }
            }
        }
        replace_broadcast(rw, op, src, rt)
    }
}
