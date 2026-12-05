//! `linalg.transpose`: its fold and canonicalization patterns (upstream `LinalgOps.cpp`)

use alloc::vec::Vec;
use mlircontext::{Contains, Dim, OpId, SSA};
use mlirformat::{linalg, Ofr};

use super::_canonicalize::*;
use crate::rewrite::{Canonicalize, Fold, FoldResult, Operands, Pattern, Rewriter};

impl<'a, O: LinalgRegistry<'a>> Fold<'a, O> for linalg::Transpose<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, c: Operands<'_, 'a>) -> FoldResult<'a> {
        Folder { b: ssa, op, c }.fold(LinalgFold::Transpose)
    }
}

impl<'a, O: LinalgRegistry<'a>> Canonicalize<'a, O> for linalg::Transpose<'a> {
    type Patterns = (FoldTransposeSplatConstant, (FoldFillWithTranspose, (FoldTransposeWithTranspose, (SwapTransposeWithBroadcast, ()))));
}

/// `FoldTransposeSplatConstant` (upstream's canonicalization pattern of the name)
pub struct FoldTransposeSplatConstant;

impl<'a, O: LinalgRegistry<'a>> Pattern<'a, O> for FoldTransposeSplatConstant {
    const NAME: &'static str = "FoldTransposeSplatConstant";

    fn matches(op: &O) -> bool {
        Contains::<linalg::Transpose<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        splat_through(rw, op, false)
    }
}

/// `FoldFillWithTranspose` (upstream's canonicalization pattern of the name)
pub struct FoldFillWithTranspose;

impl<'a, O: LinalgRegistry<'a>> Pattern<'a, O> for FoldFillWithTranspose {
    const NAME: &'static str = "FoldFillWithTranspose";

    fn matches(op: &O) -> bool {
        Contains::<linalg::Transpose<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let Some(f) = def_of::<O, linalg::Fill<'a>>(b, b.operand(op, 0)) else { return false };
        let (value, init) = (b.operand(f, 0), b.operand(op, 1));
        rw.set_before(op);
        let r = fill(rw, value, init);
        rw.replace_op(op, &r);
        true
    }
}

/// `FoldTransposeWithTranspose` (upstream's canonicalization pattern of the name)
pub struct FoldTransposeWithTranspose;

impl<'a, O: LinalgRegistry<'a>> Pattern<'a, O> for FoldTransposeWithTranspose {
    const NAME: &'static str = "FoldTransposeWithTranspose";

    fn matches(op: &O) -> bool {
        Contains::<linalg::Transpose<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let Some(d) = def_of::<O, linalg::Transpose<'a>>(b, b.operand(op, 0)) else { return false };
        let folded = Lg::permute(&dense_i64(b, d, "permutation"), &dense_i64(b, op, "permutation"));
        let (input, init) = (b.operand(d, 0), b.operand(op, 1));
        rw.set_before(op);
        let r = transpose(rw, input, init, &folded);
        rw.replace_op(op, &r);
        true
    }
}

/// `SwapTransposeWithBroadcast` (upstream's canonicalization pattern of the name)
pub struct SwapTransposeWithBroadcast;

impl<'a, O: LinalgRegistry<'a>> Pattern<'a, O> for SwapTransposeWithBroadcast {
    const NAME: &'static str = "SwapTransposeWithBroadcast";

    fn matches(op: &O) -> bool {
        Contains::<linalg::Transpose<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let input = b.operand(op, 0);
        let Some(bc) = def_of::<O, linalg::Broadcast<'a>>(b, input).filter(|_| b.uses(input).len() == 1) else { return false };
        let (dims, perm) = (dense_i64(b, bc, "dimensions"), dense_i64(b, op, "permutation"));
        let result_perm = Lg::drop_dims(&perm, &dims);
        let inv = Lg::invert(&perm);
        let result_dims: Vec<i64> = dims.iter().map(|d| inv[*d as usize]).collect();
        let (src, init) = (b.operand(bc, 0), b.operand(op, 1));
        let (shape, elem) = (Lg::dims(b.value_type(src)).unwrap_or_default(), b.value_type(src).element_type().clone());
        rw.set_before(op);
        let mut sizes = Vec::new();
        for (i, d) in shape.iter().enumerate() {
            sizes.push(if *d == Dim::DYNAMIC { Ofr::V(tensor_dim(rw, src, i)) } else { Ofr::C(*d) });
        }
        let e = empty(rw, &Lg::permute(&sizes, &result_perm), elem);
        let t = transpose(rw, src, e, &result_perm)[0];
        let r = broadcast(rw, t, init, &result_dims);
        rw.replace_op(op, &r);
        true
    }
}
