//! `linalg.unpack`: its fold and canonicalization patterns (upstream `LinalgOps.cpp`)

use mlircontext::{Contains, OpId, SSA};
use mlirformat::linalg;

use super::_canonicalize::*;
use crate::rewrite::{Canonicalize, Fold, FoldResult, Operands, Pattern, Rewriter};

impl<'a, O: LinalgRegistry<'a>> Fold<'a, O> for linalg::UnPackOp<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, c: Operands<'_, 'a>) -> FoldResult<'a> {
        Folder { b: ssa, op, c }.fold(LinalgFold::Relayout)
    }
}

impl<'a, O: LinalgRegistry<'a>> Canonicalize<'a, O> for linalg::UnPackOp<'a> {
    type Patterns = (FoldTensorCastUnPackOp, (CanonicalizeUnPackOp, ()));
}

/// `FoldTensorCastUnPackOp` (upstream's canonicalization pattern of the name)
pub struct FoldTensorCastUnPackOp;

impl<'a, O: LinalgRegistry<'a>> Pattern<'a, O> for FoldTensorCastUnPackOp {
    const NAME: &'static str = "FoldTensorCastUnPackOp";

    fn matches(op: &O) -> bool {
        Contains::<linalg::UnPackOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        relayout_cast(rw, op)
    }
}

/// `CanonicalizeUnPackOp` (upstream's canonicalization pattern of the name)
/// (upstream `UnPackOp::canonicalize`)
pub struct CanonicalizeUnPackOp;

impl<'a, O: LinalgRegistry<'a>> Pattern<'a, O> for CanonicalizeUnPackOp {
    const NAME: &'static str = "CanonicalizeUnPackOp";

    fn matches(op: &O) -> bool {
        Contains::<linalg::UnPackOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        unpack_canonicalize(rw, op)
    }
}
