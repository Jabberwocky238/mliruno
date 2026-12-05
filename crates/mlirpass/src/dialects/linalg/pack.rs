//! `linalg.pack`: its fold and canonicalization patterns (upstream `LinalgOps.cpp`)

use mlircontext::{Contains, OpId, SSA};
use mlirformat::{linalg, Ofr};

use super::_canonicalize::*;
use crate::rewrite::{Canonicalize, Fold, FoldResult, Operands, Pattern, Rewriter};

impl<'a, O: LinalgRegistry<'a>> Fold<'a, O> for linalg::PackOp<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, c: Operands<'_, 'a>) -> FoldResult<'a> {
        Folder { b: ssa, op, c }.fold(LinalgFold::Relayout)
    }
}

impl<'a, O: LinalgRegistry<'a>> Canonicalize<'a, O> for linalg::PackOp<'a> {
    type Patterns = (FoldTensorCastPackOp, (FoldFillWithPack, (CanonicalizePackOp, ())));
}

/// `FoldTensorCastPackOp` (upstream's canonicalization pattern of the name)
pub struct FoldTensorCastPackOp;

impl<'a, O: LinalgRegistry<'a>> Pattern<'a, O> for FoldTensorCastPackOp {
    const NAME: &'static str = "FoldTensorCastPackOp";

    fn matches(op: &O) -> bool {
        Contains::<linalg::PackOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        relayout_cast(rw, op)
    }
}

/// `FoldFillWithPack` (upstream's canonicalization pattern of the name)
pub struct FoldFillWithPack;

impl<'a, O: LinalgRegistry<'a>> Pattern<'a, O> for FoldFillWithPack {
    const NAME: &'static str = "FoldFillWithPack";

    fn matches(op: &O) -> bool {
        Contains::<linalg::PackOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let Some(p) = Relayout::of(b, op) else { return false };
        let Some(f) = def_of::<O, linalg::Fill<'a>>(b, p.source) else { return false };
        let value = b.operand(f, 0);
        if p.padding.is_some_and(|pad| pad != value && (ofr_int(b, Ofr::V(pad)).is_none() || ofr_int(b, Ofr::V(pad)) != ofr_int(b, Ofr::V(value)))) || b.uses(p.dest).len() != 1 {
            return false;
        }
        rw.set_before(op);
        let r = fill(rw, value, p.dest);
        rw.replace_op(op, &r);
        true
    }
}

/// `CanonicalizePackOp` (upstream's canonicalization pattern of the name)
/// (upstream `PackOp::canonicalize`)
pub struct CanonicalizePackOp;

impl<'a, O: LinalgRegistry<'a>> Pattern<'a, O> for CanonicalizePackOp {
    const NAME: &'static str = "CanonicalizePackOp";

    fn matches(op: &O) -> bool {
        Contains::<linalg::PackOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        pack_canonicalize(rw, op)
    }
}
