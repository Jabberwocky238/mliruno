//! `tosa.select`: its canonicalization patterns (upstream `TosaCanonicalizations.cpp`)

use mlircontext::{Contains, OpId};
use mlirformat::tosa;

use super::_canonicalize::*;
use mlircontext::SSA;
use crate::rewrite::{Canonicalize, Fold, FoldResult, Operands, Pattern, Rewriter};

impl<'a, O: TosaRegistry<'a>> Canonicalize<'a, O> for tosa::SelectOp<'a> {
    type Patterns = (SelectOfLogicalNot, ());
}

impl<'a, O: TosaRegistry<'a>> Fold<'a, O> for tosa::SelectOp<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, c: Operands<'_, 'a>) -> FoldResult<'a> {
        Tf { b: ssa, op, c }.fold(TosaFold::Select)
    }
}

// ---- canonicalization patterns ----

/// `SelectOfLogicalNot` (upstream's canonicalization pattern of the name)
pub struct SelectOfLogicalNot;

impl<'a, O: TosaRegistry<'a>> Pattern<'a, O> for SelectOfLogicalNot {
    const NAME: &'static str = "SelectOfLogicalNot";

    fn matches(op: &O) -> bool {
        Contains::<tosa::SelectOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let Some(not) = def_of::<O, tosa::LogicalNotOp<'a>>(b, b.operand(op, 0)) else { return false };
        let ops = alloc::vec![b.operand(not, 0), b.operand(op, 2), b.operand(op, 1)];
        for (i, v) in ops.into_iter().enumerate() {
            rw.set_operand(op, i, v);
        }
        true
    }
}
