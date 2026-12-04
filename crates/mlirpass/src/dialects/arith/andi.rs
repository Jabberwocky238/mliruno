//! `arith.andi`: its fold (upstream `AndIOp::fold`), in `_fold.rs` with the other arith ops'

use mlircontext::{OpId, SSA};
use mlirformat::arith::{self, AndI};

use super::_fold::{ArithFold, ArithRegistry, Folder};
use mlircontext::Contains;

use super::_canonicalize::*;
use crate::rewrite::{Canonicalize, Fold, FoldResult, Operands, Pattern, Rewriter};

impl<'a, O: ArithRegistry<'a> + mlircontext::Contains<AndI<'a>>> Fold<'a, O> for AndI<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, c: Operands<'_, 'a>) -> FoldResult<'a> {
        Folder { ssa, op, c }.fold(ArithFold::Andi)
    }
}

impl<'a, O: ArithRegistry<'a>> Canonicalize<'a, O> for arith::AndI<'a> {
    type Patterns = (AndIAndIConstant, (AndOfExtUI, (AndOfExtSI, ())));
}

// ---- canonicalization patterns ----

/// `AndIAndIConstant` (upstream's canonicalization pattern of the name)
pub struct AndIAndIConstant;

impl<'a, O: ArithRegistry<'a>> Pattern<'a, O> for AndIAndIConstant {
    const NAME: &'static str = "AndIAndIConstant";
    const BENEFIT: u16 = 2;

    fn matches(op: &O) -> bool {
        Contains::<arith::AndI<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        Combine { inner_const_first: false, const_on_lhs: false, fold: ConstFold::And, merge_flags: false, new: IntBin::AndI, const_first: false }.rewrite::<O, arith::AndI<'a>>(rw, op)
    }
}

/// `AndOfExtUI` (upstream's canonicalization pattern of the name)
pub struct AndOfExtUI;

impl<'a, O: ArithRegistry<'a>> Pattern<'a, O> for AndOfExtUI {
    const NAME: &'static str = "AndOfExtUI";
    const BENEFIT: u16 = 3;

    fn matches(op: &O) -> bool {
        Contains::<arith::AndI<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        hoist_ext(rw, op, IntBin::AndI, true, Nneg::Either)
    }
}

/// `AndOfExtSI` (upstream's canonicalization pattern of the name)
pub struct AndOfExtSI;

impl<'a, O: ArithRegistry<'a>> Pattern<'a, O> for AndOfExtSI {
    const NAME: &'static str = "AndOfExtSI";
    const BENEFIT: u16 = 3;

    fn matches(op: &O) -> bool {
        Contains::<arith::AndI<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        hoist_ext(rw, op, IntBin::AndI, false, Nneg::Either)
    }
}
