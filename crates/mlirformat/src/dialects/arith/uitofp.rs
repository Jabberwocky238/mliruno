use super::*;

#[mlir::op(
    "arith.uitofp",
    format = "$in (`nneg` $nonNeg^)? attr-dict `:` type($in) `to` type($out)",
    traits(SameInputOutputTensorDims(input, out), AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, SameOperandsAndResultShape, Scalarizable, Tensorizable, Vectorizable, SignlessFixedWidthIntegerLike(input), FloatLike(out), IntToFloat(input, out), Elementwise)
)]
pub struct UIToFP {
    #[name = "in"]
    pub input: ValueId,
    #[name = "nonNeg"]
    pub non_neg: bool,
    pub out: Type<'static>,
}
