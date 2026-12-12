use super::*;

/// Storage cast operation
#[mlir::op(
    "quant.scast",
    format = "$input attr-dict `:` type($input) `to` type($result)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct StorageCastOp {
    pub input: ValueId,
    pub result: Type<'static>,
}
