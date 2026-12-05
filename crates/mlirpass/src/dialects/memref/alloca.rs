//! `memref.alloca`: its canonicalization patterns (upstream `MemRefOps.cpp`)

use mlircontext::{Contains, OpId};
use mlirformat::memref;

use super::_canonicalize::*;
use crate::rewrite::{Canonicalize, Pattern, Rewriter};

impl<'a, O: MemrefRegistry<'a>> Canonicalize<'a, O> for memref::AllocaOp<'a> {
    type Patterns = (SimplifyAllocaConst, (SimplifyDeadAlloca, ()));
}

/// `SimplifyAllocaConst` (upstream's canonicalization pattern of the name)
/// (`SimplifyAllocConst` of an alloca)
pub struct SimplifyAllocaConst;

impl<'a, O: MemrefRegistry<'a>> Pattern<'a, O> for SimplifyAllocaConst {
    const NAME: &'static str = "SimplifyAllocaConst";

    fn matches(op: &O) -> bool {
        Contains::<memref::AllocaOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        simplify_alloc_const(rw, op)
    }
}

/// `SimplifyDeadAlloca` (upstream's canonicalization pattern of the name)
/// (`SimplifyDeadAlloc` of an alloca)
pub struct SimplifyDeadAlloca;

impl<'a, O: MemrefRegistry<'a>> Pattern<'a, O> for SimplifyDeadAlloca {
    const NAME: &'static str = "SimplifyDeadAlloca";

    fn matches(op: &O) -> bool {
        Contains::<memref::AllocaOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        simplify_dead_alloc(rw, op)
    }
}
