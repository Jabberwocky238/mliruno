use super::*;

#[mlir::op(
    "arith.trunci",
    format = "$in (`overflow` `` $overflowFlags^)? attr-dict `:` type($in) `to` type($out)",
    traits(SameInputOutputTensorDims(input, out), AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, SameOperandsAndResultShape, Scalarizable, Tensorizable, Vectorizable, SignlessFixedWidthIntegerLike(input, out), IntNarrower(input, out), Elementwise)
)]
pub struct TruncI {
    #[name = "in"]
    pub input: ValueId,
    #[name = "overflowFlags"]
    #[attr(dialect = "arith.overflow", default = "<none>")]
    pub overflow_flags: OverflowFlags,
    pub out: Type<'static>,
}
