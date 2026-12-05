//! `memref.alloc`: its canonicalization patterns (upstream `MemRefOps.cpp`)

use mlircontext::{Contains, OpId};
use mlirformat::memref;

use super::_canonicalize::*;
use crate::rewrite::{Canonicalize, Pattern, Rewriter};

impl<'a, O: MemrefRegistry<'a>> Canonicalize<'a, O> for memref::AllocOp<'a> {
    type Patterns = (SimplifyAllocConst, (SimplifyDeadAlloc, ()));
}

/// `SimplifyAllocConst` (upstream's canonicalization pattern of the name)
pub struct SimplifyAllocConst;

impl<'a, O: MemrefRegistry<'a>> Pattern<'a, O> for SimplifyAllocConst {
    const NAME: &'static str = "SimplifyAllocConst";

    fn matches(op: &O) -> bool {
        Contains::<memref::AllocOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        simplify_alloc_const(rw, op)
    }
}

/// `SimplifyDeadAlloc` (upstream's canonicalization pattern of the name)
pub struct SimplifyDeadAlloc;

impl<'a, O: MemrefRegistry<'a>> Pattern<'a, O> for SimplifyDeadAlloc {
    const NAME: &'static str = "SimplifyDeadAlloc";

    fn matches(op: &O) -> bool {
        Contains::<memref::AllocOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        simplify_dead_alloc(rw, op)
    }
}
