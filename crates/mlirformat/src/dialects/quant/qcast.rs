use super::*;

/// Quantize cast operation
#[mlir::op(
    "quant.qcast",
    format = "$input attr-dict `:` type($input) `to` type($result)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, AnyTypeOf<quant_FloatScalarOrTensor>(input), AnyTypeOf<quant_QuantizedScalarOrTensor>(result), SameScalarOrTensorShape(input, result), Qcast(input, result))
)]
pub struct QuantizeCastOp {
    pub input: ValueId,
    pub result: Type<'static>,
}
