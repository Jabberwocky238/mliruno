//! `arith.sitofp`: its fold (upstream `SIToFPOp::fold`), in `_fold.rs` with the other arith ops'

use mlircontext::{OpId, SSA};
use mlirformat::arith::{self, SIToFP};

use super::_fold::{ArithFold, ArithRegistry, Folder};
use mlircontext::Contains;

use super::_canonicalize::*;
use crate::rewrite::{Canonicalize, Fold, FoldResult, Operands, Pattern, Rewriter};

impl<'a, O: ArithRegistry<'a> + mlircontext::Contains<SIToFP<'a>>> Fold<'a, O> for SIToFP<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, c: Operands<'_, 'a>) -> FoldResult<'a> {
        Folder { ssa, op, c }.fold(ArithFold::Sitofp)
    }
}

impl<'a, O: ArithRegistry<'a>> Canonicalize<'a, O> for arith::SIToFP<'a> {
    type Patterns = (SIToFPOfExtSI, (SIToFPOfExtUI, ()));
}

// ---- canonicalization patterns ----

/// `SIToFPOfExtSI` (upstream's canonicalization pattern of the name)
pub struct SIToFPOfExtSI;

impl<'a, O: ArithRegistry<'a>> Pattern<'a, O> for SIToFPOfExtSI {
    const NAME: &'static str = "SIToFPOfExtSI";
    const BENEFIT: u16 = 2;

    fn matches(op: &O) -> bool {
        Contains::<arith::SIToFP<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        collapse::<O, arith::ExtSI<'a>>(rw, op, Some(Cast::SIToFP))
    }
}

/// `SIToFPOfExtUI` (upstream's canonicalization pattern of the name)
pub struct SIToFPOfExtUI;

impl<'a, O: ArithRegistry<'a>> Pattern<'a, O> for SIToFPOfExtUI {
    const NAME: &'static str = "SIToFPOfExtUI";
    const BENEFIT: u16 = 2;

    fn matches(op: &O) -> bool {
        Contains::<arith::SIToFP<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        collapse::<O, arith::ExtUI<'a>>(rw, op, Some(Cast::UIToFP))
    }
}
