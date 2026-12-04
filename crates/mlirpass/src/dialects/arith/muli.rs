//! `arith.muli`: its fold (upstream `MulIOp::fold`), in `_fold.rs` with the other arith ops'

use mlircontext::{OpId, SSA};
use mlirformat::arith::{self, MulI};

use super::_fold::{ArithFold, ArithRegistry, Folder};
use mlircontext::Contains;

use super::_canonicalize::*;
use crate::rewrite::{Canonicalize, Fold, FoldResult, Operands, Pattern, Rewriter};

impl<'a, O: ArithRegistry<'a> + mlircontext::Contains<MulI<'a>>> Fold<'a, O> for MulI<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, c: Operands<'_, 'a>) -> FoldResult<'a> {
        Folder { ssa, op, c }.fold(ArithFold::Muli)
    }
}

impl<'a, O: ArithRegistry<'a>> Canonicalize<'a, O> for arith::MulI<'a> {
    type Patterns = (MulIMulIConstant, ());
}

// ---- canonicalization patterns ----

/// `MulIMulIConstant` (upstream's canonicalization pattern of the name)
pub struct MulIMulIConstant;

impl<'a, O: ArithRegistry<'a>> Pattern<'a, O> for MulIMulIConstant {
    const NAME: &'static str = "MulIMulIConstant";
    const BENEFIT: u16 = 2;

    fn matches(op: &O) -> bool {
        Contains::<arith::MulI<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        Combine { inner_const_first: false, const_on_lhs: false, fold: ConstFold::Mul, merge_flags: true, new: IntBin::MulI, const_first: false }.rewrite::<O, arith::MulI<'a>>(rw, op)
    }
}
