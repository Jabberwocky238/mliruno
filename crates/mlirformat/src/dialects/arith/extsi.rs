use super::*;

#[mlir::op(
    "arith.extsi",
    format = "$in attr-dict `:` type($in) `to` type($out)",
    traits(SameInputOutputTensorDims(input, out), AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, SameOperandsAndResultShape, Scalarizable, Tensorizable, Vectorizable, SignlessFixedWidthIntegerLike(input, out), IntWider(input, out), Elementwise)
)]
pub struct ExtSI {
    #[name = "in"]
    pub input: ValueId,
    pub out: Type<'static>,
}
