use super::*;

/// Storage cast operation
#[mlir::op(
    "quant.scast",
    format = "$input attr-dict `:` type($input) `to` type($result)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, AnyTypeOf<quant_IntegerOrQuantizedScalarOrTensor>(input), AnyTypeOf<quant_IntegerOrQuantizedScalarOrTensor>(result), SameScalarOrTensorShape(input, result), IntegerAndQuantizedCombination(input, result), Scast(input, result))
)]
pub struct StorageCastOp {
    pub input: ValueId,
    pub result: Type<'static>,
}
