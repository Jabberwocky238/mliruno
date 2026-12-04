//! `arith.ori`: its fold (upstream `OrIOp::fold`), in `_fold.rs` with the other arith ops'

use mlircontext::{OpId, SSA};
use mlirformat::arith::{self, OrI};

use super::_fold::{ArithFold, ArithRegistry, Folder};
use mlircontext::Contains;

use super::_canonicalize::*;
use crate::rewrite::{Canonicalize, Fold, FoldResult, Operands, Pattern, Rewriter};

impl<'a, O: ArithRegistry<'a> + mlircontext::Contains<OrI<'a>>> Fold<'a, O> for OrI<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, c: Operands<'_, 'a>) -> FoldResult<'a> {
        Folder { ssa, op, c }.fold(ArithFold::Ori)
    }
}

impl<'a, O: ArithRegistry<'a>> Canonicalize<'a, O> for arith::OrI<'a> {
    type Patterns = (OrIOrIConstant, (OrOfExtUI, (OrOfExtSI, ())));
}

// ---- canonicalization patterns ----

/// `OrIOrIConstant` (upstream's canonicalization pattern of the name)
pub struct OrIOrIConstant;

impl<'a, O: ArithRegistry<'a>> Pattern<'a, O> for OrIOrIConstant {
    const NAME: &'static str = "OrIOrIConstant";
    const BENEFIT: u16 = 2;

    fn matches(op: &O) -> bool {
        Contains::<arith::OrI<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        Combine { inner_const_first: false, const_on_lhs: false, fold: ConstFold::Or, merge_flags: false, new: IntBin::OrI, const_first: false }.rewrite::<O, arith::OrI<'a>>(rw, op)
    }
}

/// `OrOfExtUI` (upstream's canonicalization pattern of the name)
pub struct OrOfExtUI;

impl<'a, O: ArithRegistry<'a>> Pattern<'a, O> for OrOfExtUI {
    const NAME: &'static str = "OrOfExtUI";
    const BENEFIT: u16 = 3;

    fn matches(op: &O) -> bool {
        Contains::<arith::OrI<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        hoist_ext(rw, op, IntBin::OrI, true, Nneg::Both)
    }
}

/// `OrOfExtSI` (upstream's canonicalization pattern of the name)
pub struct OrOfExtSI;

impl<'a, O: ArithRegistry<'a>> Pattern<'a, O> for OrOfExtSI {
    const NAME: &'static str = "OrOfExtSI";
    const BENEFIT: u16 = 3;

    fn matches(op: &O) -> bool {
        Contains::<arith::OrI<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        hoist_ext(rw, op, IntBin::OrI, false, Nneg::Both)
    }
}
