use super::*;

/// Dequantize cast operation
#[mlir::op(
    "quant.dcast",
    format = "$input attr-dict `:` type($input) `to` type($result)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, AnyTypeOf<quant_QuantizedScalarOrTensor>(input), AnyTypeOf<quant_FloatScalarOrTensor>(result), SameScalarOrTensorShape(input, result), Dcast(input, result))
)]
pub struct DequantizeCastOp {
    pub input: ValueId,
    pub result: Type<'static>,
}
