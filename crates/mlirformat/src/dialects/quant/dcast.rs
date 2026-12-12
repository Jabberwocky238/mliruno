use super::*;

/// Dequantize cast operation
#[mlir::op(
    "quant.dcast",
    format = "$input attr-dict `:` type($input) `to` type($result)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct DequantizeCastOp {
    pub input: ValueId,
    pub result: Type<'static>,
}
