use super::*;

#[mlir::op(
    "arith.sitofp",
    format = "$in attr-dict `:` type($in) `to` type($out)",
    traits(SameInputOutputTensorDims(input, out), AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, SameOperandsAndResultShape, Scalarizable, Tensorizable, Vectorizable, SignlessFixedWidthIntegerLike(input), FloatLike(out), IntToFloat(input, out), Elementwise)
)]
pub struct SIToFP {
    #[name = "in"]
    pub input: ValueId,
    pub out: Type<'static>,
}
