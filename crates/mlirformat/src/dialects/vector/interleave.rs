use super::*;

#[mlir::op(
    "vector.interleave",
    format = "$lhs `,` $rhs attr-dict `:` type($lhs) `->` type($result)",
    results(result),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable)
)]
pub struct InterleaveOp {
    #[slot(lhs_ty)]
    pub lhs: ValueId,
    #[slot(lhs_ty)]
    pub rhs: ValueId,
    pub lhs_ty: Type<'static>,
    pub result: Type<'static>,
}
