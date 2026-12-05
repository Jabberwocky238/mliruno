//! `memref.copy`: its fold and canonicalization patterns (upstream `MemRefOps.cpp`)

use mlircontext::{Contains, Dim, OpId, ValueId, SSA};
use mlirformat::memref;

use super::_canonicalize::*;
use crate::rewrite::{Canonicalize, Fold, FoldResult, Operands, Pattern, Rewriter};

impl<'a, O: MemrefRegistry<'a>> Fold<'a, O> for memref::CopyOp<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, _: Operands<'_, 'a>) -> FoldResult<'a> {
        Folder { b: ssa, op }.fold(MemrefFold::Copy)
    }
}

impl<'a, O: MemrefRegistry<'a>> Canonicalize<'a, O> for memref::CopyOp<'a> {
    type Patterns = (FoldEmptyCopy, (FoldSelfCopy, ()));
}

/// `FoldEmptyCopy` (upstream's canonicalization pattern of the name)
pub struct FoldEmptyCopy;

impl<'a, O: MemrefRegistry<'a>> Pattern<'a, O> for FoldEmptyCopy {
    const NAME: &'static str = "FoldEmptyCopy";

    fn matches(op: &O) -> bool {
        Contains::<memref::CopyOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let empty = |v: &ValueId| b.value_type(*v).shape().is_some_and(|d| d.contains(&Dim::Static(0)));
        if !b.operands(op).iter().any(empty) {
            return false;
        }
        rw.erase_op(op);
        true
    }
}

/// `FoldSelfCopy` (upstream's canonicalization pattern of the name)
pub struct FoldSelfCopy;

impl<'a, O: MemrefRegistry<'a>> Pattern<'a, O> for FoldSelfCopy {
    const NAME: &'static str = "FoldSelfCopy";

    fn matches(op: &O) -> bool {
        Contains::<memref::CopyOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        if rw.ssa().operand(op, 0) != rw.ssa().operand(op, 1) {
            return false;
        }
        rw.erase_op(op);
        true
    }
}
