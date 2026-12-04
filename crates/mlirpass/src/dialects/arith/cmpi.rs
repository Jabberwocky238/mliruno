//! `arith.cmpi`: its fold (upstream `CmpIOp::fold`), in `_fold.rs` with the other arith ops'

use mlircontext::{OpId, SSA};
use mlirformat::arith::{self, CmpI};

use super::_fold::{ArithFold, ArithRegistry, Folder};
use mlircontext::Contains;

use super::_canonicalize::*;
use crate::rewrite::{Canonicalize, Fold, FoldResult, Operands, Pattern, Rewriter};

impl<'a, O: ArithRegistry<'a> + mlircontext::Contains<CmpI<'a>>> Fold<'a, O> for CmpI<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, c: Operands<'_, 'a>) -> FoldResult<'a> {
        Folder { ssa, op, c }.fold(ArithFold::Cmpi)
    }
}

impl<'a, O: ArithRegistry<'a>> Canonicalize<'a, O> for arith::CmpI<'a> {
    type Patterns = (CmpIExtSI, (CmpIExtUI, ()));
}

// ---- canonicalization patterns ----

/// `CmpIExtSI` (upstream's canonicalization pattern of the name)
pub struct CmpIExtSI;

impl<'a, O: ArithRegistry<'a>> Pattern<'a, O> for CmpIExtSI {
    const NAME: &'static str = "CmpIExtSI";
    const BENEFIT: u16 = 3;

    fn matches(op: &O) -> bool {
        Contains::<arith::CmpI<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        cmpi_of_ext::<O, arith::ExtSI<'a>>(rw, op)
    }
}

/// `CmpIExtUI` (upstream's canonicalization pattern of the name)
pub struct CmpIExtUI;

impl<'a, O: ArithRegistry<'a>> Pattern<'a, O> for CmpIExtUI {
    const NAME: &'static str = "CmpIExtUI";
    const BENEFIT: u16 = 3;

    fn matches(op: &O) -> bool {
        Contains::<arith::CmpI<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        cmpi_of_ext::<O, arith::ExtUI<'a>>(rw, op)
    }
}
