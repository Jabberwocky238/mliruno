use super::*;

/// Quantize cast operation
#[mlir::op(
    "quant.qcast",
    format = "$input attr-dict `:` type($input) `to` type($result)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct QuantizeCastOp {
    pub input: ValueId,
    pub result: Type<'static>,
}
