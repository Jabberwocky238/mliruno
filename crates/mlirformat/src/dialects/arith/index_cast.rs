use super::*;

#[mlir::op("arith.index_cast", format = "$in attr-dict `:` type($in) `to` type($out)", results(out), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, SameOperandsAndResultShape, Scalarizable, Tensorizable, Vectorizable), effects())]
pub struct IndexCast<'a> {
    #[slot(in_ty, name = "in")]
    pub input: ValueId,
    pub in_ty: Type<'a>,
    pub out: Type<'a>,
}
