//! `vector.maskedstore`: its fold (upstream `MaskedStoreOp::fold`, in `_canonicalize.rs` with the other vector ops'); its canonicalization patterns (upstream `VectorOps.cpp`)

use mlircontext::{Contains, OpId, SSA};
use mlirformat::vector;

use super::_canonicalize::*;
use crate::rewrite::{Canonicalize, Fold, FoldResult, Operands, Pattern, Rewriter};

impl<'a, O: VectorRegistry<'a>> Fold<'a, O> for vector::MaskedStoreOp<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, c: Operands<'_, 'a>) -> FoldResult<'a> {
        Folder { b: ssa, op, c }.fold(VectorFold::Maskedstore)
    }
}

impl<'a, O: VectorRegistry<'a>> Canonicalize<'a, O> for vector::MaskedStoreOp<'a> {
    type Patterns = (MaskedStoreFolder, ());
}

// ---- canonicalization patterns ----

/// `MaskedStoreFolder` (upstream's canonicalization pattern of the name)
pub struct MaskedStoreFolder;

impl<'a, O: VectorRegistry<'a>> Pattern<'a, O> for MaskedStoreFolder {
    const NAME: &'static str = "MaskedStoreFolder";

    fn matches(op: &O) -> bool {
        Contains::<vector::MaskedStoreOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        masked_store_fold(rw, op)
    }
}
