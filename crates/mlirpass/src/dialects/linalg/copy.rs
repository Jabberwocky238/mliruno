//! `linalg.copy`: its fold and canonicalization patterns (upstream `LinalgOps.cpp`)

use mlircontext::{Contains, OpId, SSA};
use mlirformat::linalg;

use super::_canonicalize::*;
use crate::rewrite::{Canonicalize, Fold, FoldResult, Operands, Pattern, Rewriter};

impl<'a, O: LinalgRegistry<'a>> Fold<'a, O> for linalg::Copy<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, c: Operands<'_, 'a>) -> FoldResult<'a> {
        Folder { b: ssa, op, c }.fold(LinalgFold::Structured)
    }
}

impl<'a, O: LinalgRegistry<'a>> Canonicalize<'a, O> for linalg::Copy<'a> {
    type Patterns = (EraseSelfCopy, (FoldFillWithCopy, ()));
}

/// `EraseSelfCopy` (upstream's canonicalization pattern of the name)
pub struct EraseSelfCopy;

impl<'a, O: LinalgRegistry<'a>> Pattern<'a, O> for EraseSelfCopy {
    const NAME: &'static str = "EraseSelfCopy";

    fn matches(op: &O) -> bool {
        Contains::<linalg::Copy<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let (inputs, outputs) = (linalg::Copy::inputs(b, op).to_vec(), linalg::Copy::outputs(b, op).to_vec());
        if inputs != outputs {
            return false;
        }
        if pure_buffer(b, op) {
            rw.erase_op(op);
        } else {
            rw.replace_op(op, &inputs);
        }
        true
    }
}

/// `FoldFillWithCopy` (upstream's canonicalization pattern of the name)
pub struct FoldFillWithCopy;

impl<'a, O: LinalgRegistry<'a>> Pattern<'a, O> for FoldFillWithCopy {
    const NAME: &'static str = "FoldFillWithCopy";

    fn matches(op: &O) -> bool {
        Contains::<linalg::Copy<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let (input, output) = (b.operand(op, 0), b.operand(op, 1));
        let from = def_of::<O, linalg::Fill<'a>>(b, input).map(|f| b.operand(f, 0));
        let into = def_of::<O, linalg::Fill<'a>>(b, output).map(|f| b.operand(f, 1));
        rw.set_before(op);
        let r = match (from, into) {
            (Some(value), _) => fill(rw, value, output),
            (None, Some(init)) => copy(rw, input, init),
            _ => return false,
        };
        rw.replace_op(op, &r);
        true
    }
}
