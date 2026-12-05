//! `vector.interleave`: its canonicalization patterns (upstream `VectorOps.cpp`)

use mlircontext::{Contains, Def, OpId};
use mlirformat::vector;

use super::_canonicalize::*;
use crate::rewrite::{Canonicalize, Pattern, Rewriter};

impl<'a, O: VectorRegistry<'a>> Canonicalize<'a, O> for vector::InterleaveOp<'a> {
    type Patterns = (InterleaveDeinterleaveFolder, ());
}

// ---- canonicalization patterns ----

/// `InterleaveDeinterleaveFolder` (upstream's canonicalization pattern of the name)
pub struct InterleaveDeinterleaveFolder;

impl<'a, O: VectorRegistry<'a>> Pattern<'a, O> for InterleaveDeinterleaveFolder {
    const NAME: &'static str = "InterleaveDeinterleaveFolder";

    fn matches(op: &O) -> bool {
        Contains::<vector::InterleaveOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let (l, r) = (b.operand(op, 0), b.operand(op, 1));
        let (Def::Result(dl, 0), Def::Result(dr, 1)) = (b.def(l), b.def(r)) else { return false };
        if dl != dr || !b.is::<vector::DeinterleaveOp<'a>>(dl) {
            return false;
        }
        let src = b.operand(dl, 0);
        rw.replace_op(op, &[src]);
        true
    }
}
