use super::*;

#[mlir::op(
    "arith.extui",
    format = "$in (`nneg` $nonNeg^)? attr-dict `:` type($in) `to` type($out)",
    results(out),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, NoMemoryEffect, SameOperandsAndResultShape, Scalarizable, Tensorizable, Vectorizable)
)]
pub struct ExtUI {
    #[slot(in_ty, name = "in")]
    pub input: ValueId,
    #[attr(name = "nonNeg")]
    pub non_neg: bool,
    pub in_ty: Type<'static>,
    pub out: Type<'static>,
}
