//! `vector.maskedload`: its fold (upstream `MaskedLoadOp::fold`, in `_canonicalize.rs` with the other vector ops'); its canonicalization patterns (upstream `VectorOps.cpp`)

use mlircontext::{Contains, OpId, SSA};
use mlirformat::vector;

use super::_canonicalize::*;
use crate::rewrite::{Canonicalize, Fold, FoldResult, Operands, Pattern, Rewriter};

impl<'a, O: VectorRegistry<'a>> Fold<'a, O> for vector::MaskedLoadOp<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, c: Operands<'_, 'a>) -> FoldResult<'a> {
        Folder { b: ssa, op, c }.fold(VectorFold::Maskedload)
    }
}

impl<'a, O: VectorRegistry<'a>> Canonicalize<'a, O> for vector::MaskedLoadOp<'a> {
    type Patterns = (MaskedLoadFolder, ());
}

// ---- canonicalization patterns ----

/// `MaskedLoadFolder` (upstream's canonicalization pattern of the name)
pub struct MaskedLoadFolder;

impl<'a, O: VectorRegistry<'a>> Pattern<'a, O> for MaskedLoadFolder {
    const NAME: &'static str = "MaskedLoadFolder";

    fn matches(op: &O) -> bool {
        Contains::<vector::MaskedLoadOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        masked_load_fold(rw, op)
    }
}
