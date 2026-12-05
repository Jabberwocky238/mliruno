//! `vector.expandload`: its canonicalization patterns (upstream `VectorOps.cpp`)

use mlircontext::{Contains, OpId};
use mlirformat::vector;

use super::_canonicalize::*;
use crate::rewrite::{Canonicalize, Pattern, Rewriter};

impl<'a, O: VectorRegistry<'a>> Canonicalize<'a, O> for vector::ExpandLoadOp<'a> {
    type Patterns = (ExpandLoadFolder, ());
}

// ---- canonicalization patterns ----

/// `ExpandLoadFolder` (upstream's canonicalization pattern of the name)
pub struct ExpandLoadFolder;

impl<'a, O: VectorRegistry<'a>> Pattern<'a, O> for ExpandLoadFolder {
    const NAME: &'static str = "ExpandLoadFolder";

    fn matches(op: &O) -> bool {
        Contains::<vector::ExpandLoadOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        masked_load_fold(rw, op)
    }
}
