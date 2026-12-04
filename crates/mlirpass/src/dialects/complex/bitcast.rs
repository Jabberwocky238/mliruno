//! `complex.bitcast`: its fold (upstream `BitcastOp::fold`) and its canonicalization patterns
//! (upstream `MergeComplexBitcast`, `MergeArithBitcast`): two bitcasts in a row are one

use alloc::vec::Vec;
use mlircontext::{Contains, OpId, SSA, Type};
use mlirformat::arith;
use mlirformat::complex::{BitcastOp, BitcastOpParts};

use super::_fold::{def_of, fold, ComplexRegistry, Kind};
use crate::rewrite::{Canonicalize, Fold, FoldResult, Operands, Pattern, Rewriter};

impl<'a, O: ComplexRegistry<'a> + Contains<BitcastOp<'a>>> Fold<'a, O> for BitcastOp<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, c: Operands<'_, 'a>) -> FoldResult<'a> {
        fold(ssa, op, c, Kind::Bitcast)
    }
}

/// `MergeComplexBitcast`: a `complex.bitcast` of a bitcast is one bitcast of the first's source,
/// a `complex.bitcast` when either side is complex, an `arith.bitcast` otherwise
pub struct MergeComplexBitcast;

impl<'a, O: ComplexRegistry<'a> + Contains<BitcastOp<'a>> + Contains<arith::Bitcast<'a>>> Pattern<'a, O> for MergeComplexBitcast {
    const NAME: &'static str = "MergeComplexBitcast";

    fn matches(op: &O) -> bool {
        Contains::<BitcastOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let ty = b.value_type(b.result(op, 0)).clone();
        let src = b.operand(op, 0);
        let (complex, from) = if let Some(d) = def_of::<O, BitcastOp<'a>>(b, src) {
            let from = b.operand(d, 0);
            (matches!(ty, Type::Complex(_)) || matches!(b.value_type(from), Type::Complex(_)), from)
        } else if let Some(d) = def_of::<O, arith::Bitcast<'a>>(b, src) {
            (true, b.operand(d, 0))
        } else {
            return false;
        };
        let ft = b.value_type(from).clone();
        if complex {
            let state = BitcastOp::state(BitcastOpParts { operand: from, in_ty: ft, result: ty }, Vec::new(), None);
            rw.replace_with(op, BitcastOp::default(), state);
        } else {
            let state = arith::Bitcast::state(arith::BitcastParts { input: from, in_ty: ft, out: ty }, Vec::new(), None);
            rw.replace_with(op, arith::Bitcast::default(), state);
        }
        true
    }
}

/// `MergeArithBitcast`: an `arith.bitcast` of a `complex.bitcast` is one `complex.bitcast`
pub struct MergeArithBitcast;

impl<'a, O: ComplexRegistry<'a> + Contains<BitcastOp<'a>> + Contains<arith::Bitcast<'a>>> Pattern<'a, O> for MergeArithBitcast {
    const NAME: &'static str = "MergeArithBitcast";

    fn matches(op: &O) -> bool {
        Contains::<arith::Bitcast<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let Some(d) = def_of::<O, BitcastOp<'a>>(b, b.operand(op, 0)) else { return false };
        let from = b.operand(d, 0);
        let (ft, ty) = (b.value_type(from).clone(), b.value_type(b.result(op, 0)).clone());
        let state = BitcastOp::state(BitcastOpParts { operand: from, in_ty: ft, result: ty }, Vec::new(), None);
        rw.replace_with(op, BitcastOp::default(), state);
        true
    }
}

impl<'a, O: ComplexRegistry<'a> + Contains<BitcastOp<'a>> + Contains<arith::Bitcast<'a>>> Canonicalize<'a, O> for BitcastOp<'a> {
    type Patterns = (MergeComplexBitcast, (MergeArithBitcast, ()));
}
