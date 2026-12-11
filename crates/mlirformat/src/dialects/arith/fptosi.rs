use super::*;

#[mlir::op(
    "arith.fptosi",
    format = "$in attr-dict `:` type($in) `to` type($out)",
    traits(SameInputOutputTensorDims(input, out), AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, SameOperandsAndResultShape, Scalarizable, Tensorizable, Vectorizable, FloatLike(input), SignlessFixedWidthIntegerLike(out), FloatToInt(input, out), Elementwise)
)]
pub struct FPToSI {
    #[name = "in"]
    pub input: ValueId,
    pub out: Type<'static>,
}
