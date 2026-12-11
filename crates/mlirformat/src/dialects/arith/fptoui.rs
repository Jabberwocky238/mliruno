use super::*;

#[mlir::op(
    "arith.fptoui",
    format = "$in attr-dict `:` type($in) `to` type($out)",
    traits(SameInputOutputTensorDims(input, out), AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, SameOperandsAndResultShape, Scalarizable, Tensorizable, Vectorizable, FloatLike(input), SignlessFixedWidthIntegerLike(out), FloatToInt(input, out), Elementwise)
)]
pub struct FPToUI {
    #[name = "in"]
    pub input: ValueId,
    pub out: Type<'static>,
}
