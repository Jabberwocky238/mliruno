//! `tensor.cast`: its canonicalization patterns (upstream `TensorOps.cpp`)

use alloc::vec::Vec;
use mlircontext::{Contains, Dim, OpId, Type};
use mlirformat::{tensor, Ofr};

use super::_canonicalize::*;
use crate::rewrite::{Canonicalize, Pattern, Rewriter};

impl<'a, O: TensorRegistry<'a>> Canonicalize<'a, O> for tensor::CastOp<'a> {
    type Patterns = (ChainedTensorCast, (TensorCastExtractSlice, (FoldEmptyTensorWithCastOp, ())));
}

/// `ChainedTensorCast` (upstream's canonicalization pattern of the name)
pub struct ChainedTensorCast;

impl<'a, O: TensorRegistry<'a>> Pattern<'a, O> for ChainedTensorCast {
    const NAME: &'static str = "ChainedTensorCast";

    fn matches(op: &O) -> bool {
        Contains::<tensor::CastOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let Some(inner) = def_of::<O, tensor::CastOp<'a>>(b, b.operand(op, 0)) else { return false };
        let src = b.operand(inner, 0);
        let (s, m, r) = (b.value_type(src).clone(), result_ty(b, inner), result_ty(b, op));
        let Some(first) = Tn::join(&s, &m).and_then(|j| Tn::join(&j, &r)) else { return false };
        if Some(first) != Tn::join(&s, &r) {
            return false;
        }
        replace_with_cast(rw, op, src, r);
        true
    }
}

/// `TensorCastExtractSlice` (upstream's canonicalization pattern of the name)
pub struct TensorCastExtractSlice;

impl<'a, O: TensorRegistry<'a>> Pattern<'a, O> for TensorCastExtractSlice {
    const NAME: &'static str = "TensorCastExtractSlice";

    fn matches(op: &O) -> bool {
        Contains::<tensor::CastOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let rt = result_ty(b, op);
        let Some(rdims) = Tn::ranked(&rt).and_then(|_| rt.dims()) else { return false };
        let Some(ext) = def_of::<O, tensor::ExtractSliceOp<'a>>(b, b.operand(op, 0)) else { return false };
        if !cast_into_producer(b, op) || Some(&rdims) == b.value_type(b.operand(op, 0)).dims().as_ref() {
            return false;
        }
        let Some([o, mut s, t]) = slice_lists(b, ext) else { return false };
        let mask = Tn::rank_reduction_mask(&dense_i64(b, ext, "static_sizes"), &result_ty(b, ext).dims().unwrap_or_default(), false);
        let mut j = 0;
        for (i, size) in s.iter_mut().enumerate() {
            if mask.as_ref().is_some_and(|m| m.contains(&i)) {
                continue;
            }
            let d = rdims[j];
            j += 1;
            if d != Dim::DYNAMIC {
                *size = Ofr::C(d);
            }
        }
        let src = b.operand(ext, 0);
        rw.set_before(op);
        let v = extract_slice(rw, src, &[o, s, t], rt);
        rw.replace_op(op, &[v]);
        true
    }
}

/// `FoldEmptyTensorWithCastOp` (upstream's canonicalization pattern of the name)
pub struct FoldEmptyTensorWithCastOp;

impl<'a, O: TensorRegistry<'a>> Pattern<'a, O> for FoldEmptyTensorWithCastOp {
    const NAME: &'static str = "FoldEmptyTensorWithCastOp";

    fn matches(op: &O) -> bool {
        Contains::<tensor::CastOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        if !cast_into_producer(b, op) {
            return false;
        }
        let Some(e) = def_of::<O, tensor::EmptyOp<'a>>(b, b.operand(op, 0)) else { return false };
        let rt = result_ty(b, op);
        let (Some(rs), Some(ed)) = (rt.dims(), result_ty(b, e).dims()) else { return false };
        let mut dynamic = b.operands(e).iter();
        let mut dims = Vec::new();
        let mut kept = Vec::new();
        for (n, cur) in rs.iter().zip(&ed) {
            if *cur != Dim::DYNAMIC {
                if *n == Dim::DYNAMIC || n != cur {
                    return false;
                }
                dims.push(*cur);
                continue;
            }
            let v = *dynamic.next().expect("dynamic size");
            if *n != Dim::DYNAMIC {
                dims.push(*n);
            } else {
                dims.push(Dim::DYNAMIC);
                kept.push(v);
            }
        }
        let encoding = Tn::ranked(&rt).map(|s| s.extras.clone()).unwrap_or_default();
        let result = Tn::tensor(&dims, rt.element_type().clone(), encoding);
        let parts = tensor::EmptyOpParts { dynamic_sizes: kept, dynamic_sizes_ty: Type::Index, result };
        rw.replace_with(op, tensor::EmptyOp::default(), tensor::EmptyOp::state(parts, Vec::new(), None));
        true
    }
}
