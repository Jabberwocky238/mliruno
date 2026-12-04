//! `arith.bitcast`: its fold (upstream `BitcastOp::fold`), in `_fold.rs` with the other arith ops'

use mlircontext::{OpId, SSA};
use mlirformat::arith::{self, Bitcast};

use super::_fold::{ArithFold, ArithRegistry, Folder};
use mlircontext::Contains;

use super::_canonicalize::*;
use crate::rewrite::{Canonicalize, Fold, FoldResult, Operands, Pattern, Rewriter};

impl<'a, O: ArithRegistry<'a> + mlircontext::Contains<Bitcast<'a>>> Fold<'a, O> for Bitcast<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, c: Operands<'_, 'a>) -> FoldResult<'a> {
        Folder { ssa, op, c }.fold(ArithFold::Bitcast)
    }
}

impl<'a, O: ArithRegistry<'a>> Canonicalize<'a, O> for arith::Bitcast<'a> {
    type Patterns = (BitcastOfBitcast, ());
}

// ---- canonicalization patterns ----

/// `BitcastOfBitcast` (upstream's canonicalization pattern of the name)
pub struct BitcastOfBitcast;

impl<'a, O: ArithRegistry<'a>> Pattern<'a, O> for BitcastOfBitcast {
    const NAME: &'static str = "BitcastOfBitcast";
    const BENEFIT: u16 = 2;

    fn matches(op: &O) -> bool {
        Contains::<arith::Bitcast<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        collapse::<O, arith::Bitcast<'a>>(rw, op, Some(Cast::Bitcast))
    }
}
