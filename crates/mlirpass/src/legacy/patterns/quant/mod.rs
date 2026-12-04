use crate::{Body, Fold, Folded, OpId};
use mlirformat::quant;

#[derive(Clone, Copy)]
enum Cast {
    Dequantize,
    Quantize,
    Storage,
}

impl Cast {
    /// The op defining `v` that this cast undoes
    fn undone<'a>(self, b: &Body<'a>, v: crate::ValueId) -> Option<OpId> {
        match self {
            Cast::Dequantize => b.def_of::<quant::QuantizeCastOp>(v),
            Cast::Quantize => b.def_of::<quant::DequantizeCastOp>(v),
            Cast::Storage => b.def_of::<quant::StorageCastOp>(v),
        }
    }
}

crate::patterns::canonicalize::op_folds!(implement_folds, QuantCanon::fold;
    quant::DequantizeCastOp => Cast::Dequantize,
    quant::QuantizeCastOp => Cast::Quantize,
    quant::StorageCastOp => Cast::Storage,
);

pub struct QuantCanon;

impl QuantCanon {
    fn fold<'a>(b: &mut Body<'a>, op: OpId, _: &[Option<mlirformat::Attribute<'a>>], cast: Cast) -> Fold<'a> {
        let Some(src) = cast.undone(b, b[op].operands()[0]) else { return Fold::Failed };
        let input = b[src].operands()[0];
        if b[input].ty != b[b[op].results[0]].ty {
            return Fold::Failed;
        }
        Fold::Results(alloc::vec![Folded::Value(input)])
    }
}
