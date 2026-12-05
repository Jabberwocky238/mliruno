//! `memref.realloc`: its canonicalization pattern (upstream `MemRefOps.cpp`)

use mlircontext::{Contains, OpId};
use mlirformat::memref;

use super::_canonicalize::*;
use crate::rewrite::{Canonicalize, Pattern, Rewriter};

impl<'a, O: MemrefRegistry<'a>> Canonicalize<'a, O> for memref::ReallocOp<'a> {
    type Patterns = (SimplifyDeadRealloc, ());
}

/// `SimplifyDeadRealloc` (upstream's canonicalization pattern of the name)
pub struct SimplifyDeadRealloc;

impl<'a, O: MemrefRegistry<'a>> Pattern<'a, O> for SimplifyDeadRealloc {
    const NAME: &'static str = "SimplifyDeadRealloc";

    fn matches(op: &O) -> bool {
        Contains::<memref::ReallocOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        simplify_dead_alloc(rw, op)
    }
}
