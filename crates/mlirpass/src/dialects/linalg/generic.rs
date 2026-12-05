//! `linalg.generic`: its fold and canonicalization pattern (upstream `LinalgOps.cpp`)

use mlircontext::{Contains, OpId, SSA};
use mlirformat::linalg;

use super::_canonicalize::*;
use crate::rewrite::{Canonicalize, Fold, FoldResult, Operands, Pattern, Rewriter};

impl<'a, O: LinalgRegistry<'a>> Fold<'a, O> for linalg::Generic<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, c: Operands<'_, 'a>) -> FoldResult<'a> {
        Folder { b: ssa, op, c }.fold(LinalgFold::Structured)
    }
}

impl<'a, O: LinalgRegistry<'a>> Canonicalize<'a, O> for linalg::Generic<'a> {
    type Patterns = (EraseIdentityGenericOp, ());
}

/// `EraseIdentityGenericOp` (upstream's canonicalization pattern of the name)
/// (`EraseIdentityLinalgOp` of a generic)
pub struct EraseIdentityGenericOp;

impl<'a, O: LinalgRegistry<'a>> Pattern<'a, O> for EraseIdentityGenericOp {
    const NAME: &'static str = "EraseIdentityGenericOp";

    fn matches(op: &O) -> bool {
        Contains::<linalg::Generic<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        erase_identity(rw, op)
    }
}
