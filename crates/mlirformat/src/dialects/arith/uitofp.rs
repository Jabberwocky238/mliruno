use super::*;

#[mlir::op("arith.uitofp", format = "$in (`nneg` $nonNeg^)? attr-dict `:` type($in) `to` type($out)", results(out), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, SameOperandsAndResultShape, Scalarizable, Tensorizable, Vectorizable), effects(), ods("nonNeg" = C::Unit))]
pub struct UIToFP<'a> {
    #[slot(in_ty, name = "in")]
    pub input: ValueId,
    #[attr(name = "nonNeg")]
    pub non_neg: bool,
    pub in_ty: Type<'a>,
    pub out: Type<'a>,
}
