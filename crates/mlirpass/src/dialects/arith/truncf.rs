//! `arith.truncf`: its fold (upstream `TruncFOp::fold`), in `_fold.rs` with the other arith ops'

use mlircontext::{OpId, SSA};
use mlirformat::arith::{self, TruncF};

use super::_fold::{ArithFold, ArithRegistry, Folder};
use mlircontext::Contains;

use super::_canonicalize::*;
use crate::rewrite::{Canonicalize, Fold, FoldResult, Operands, Pattern, Rewriter};

impl<'a, O: ArithRegistry<'a> + mlircontext::Contains<TruncF<'a>>> Fold<'a, O> for TruncF<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, c: Operands<'_, 'a>) -> FoldResult<'a> {
        Folder { ssa, op, c }.fold(ArithFold::Truncf)
    }
}

impl<'a, O: ArithRegistry<'a>> Canonicalize<'a, O> for arith::TruncF<'a> {
    type Patterns = (TruncFSIToFPToSIToFP, (TruncFUIToFPToUIToFP, ()));
}

// ---- canonicalization patterns ----

/// `TruncFSIToFPToSIToFP` (upstream's canonicalization pattern of the name)
pub struct TruncFSIToFPToSIToFP;

impl<'a, O: ArithRegistry<'a>> Pattern<'a, O> for TruncFSIToFPToSIToFP {
    const NAME: &'static str = "TruncFSIToFPToSIToFP";
    const BENEFIT: u16 = 2;

    fn matches(op: &O) -> bool {
        Contains::<arith::TruncF<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        truncf_of_itofp(rw, op, false)
    }
}

/// `TruncFUIToFPToUIToFP` (upstream's canonicalization pattern of the name)
pub struct TruncFUIToFPToUIToFP;

impl<'a, O: ArithRegistry<'a>> Pattern<'a, O> for TruncFUIToFPToUIToFP {
    const NAME: &'static str = "TruncFUIToFPToUIToFP";
    const BENEFIT: u16 = 2;

    fn matches(op: &O) -> bool {
        Contains::<arith::TruncF<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        truncf_of_itofp(rw, op, true)
    }
}
