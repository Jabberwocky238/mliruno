//! `quant.qcast`: its fold (upstream `QuantizeCastOp::fold`): of a `DequantizeCastOp`, that one's input

use mlircontext::{Contains, OpId, Registry, SSA};
use mlirformat::quant::{QuantizeCastOp, DequantizeCastOp};

use crate::rewrite::{Fold, FoldResult, Operands};

impl<'a, O: Registry + Contains<QuantizeCastOp<'a>> + Contains<DequantizeCastOp<'a>>> Fold<'a, O> for QuantizeCastOp<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, _: Operands<'_, 'a>) -> FoldResult<'a> {
        super::_fold::undo::<O, DequantizeCastOp<'a>>(ssa, op)
    }
}
