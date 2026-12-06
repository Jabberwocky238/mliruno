use super::*;

#[mlir::op(
    "arith.uitofp",
    format = "$in (`nneg` $nonNeg^)? attr-dict `:` type($in) `to` type($out)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, NoMemoryEffect, SameOperandsAndResultShape, Scalarizable, Tensorizable, Vectorizable)
)]
pub struct UIToFP {
    #[name = "in"]
    pub input: ValueId,
    #[attr(name = "nonNeg")]
    pub non_neg: bool,
    pub out: Type<'static>,
}
