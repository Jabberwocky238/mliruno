//! `quant.dcast`: its fold (upstream `DequantizeCastOp::fold`): of a `QuantizeCastOp`, that one's input

use mlircontext::{Contains, OpId, Registry, SSA};
use mlirformat::quant::{DequantizeCastOp, QuantizeCastOp};

use crate::rewrite::{Fold, FoldResult, Operands};

impl<'a, O: Registry + Contains<DequantizeCastOp<'a>> + Contains<QuantizeCastOp<'a>>> Fold<'a, O> for DequantizeCastOp<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, _: Operands<'_, 'a>) -> FoldResult<'a> {
        super::_fold::undo::<O, QuantizeCastOp<'a>>(ssa, op)
    }
}
