//! `vector.compressstore`: its canonicalization patterns (upstream `VectorOps.cpp`)

use mlircontext::{Contains, OpId};
use mlirformat::vector;

use super::_canonicalize::*;
use crate::rewrite::{Canonicalize, Pattern, Rewriter};

impl<'a, O: VectorRegistry<'a>> Canonicalize<'a, O> for vector::CompressStoreOp<'a> {
    type Patterns = (CompressStoreFolder, ());
}

// ---- canonicalization patterns ----

/// `CompressStoreFolder` (upstream's canonicalization pattern of the name)
pub struct CompressStoreFolder;

impl<'a, O: VectorRegistry<'a>> Pattern<'a, O> for CompressStoreFolder {
    const NAME: &'static str = "CompressStoreFolder";

    fn matches(op: &O) -> bool {
        Contains::<vector::CompressStoreOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        masked_store_fold(rw, op)
    }
}
