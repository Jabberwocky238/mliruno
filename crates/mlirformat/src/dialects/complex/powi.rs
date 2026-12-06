use super::*;

#[mlir::op(
    "complex.powi",
    format = "$lhs `,` $rhs (`fastmath` `` $fastmath^)? attr-dict `:` type($result) `,` type($rhs)",
    results(result),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, NoMemoryEffect, SameOperandsAndResultShape)
)]
pub struct PowiOp {
    #[slot(result)]
    pub lhs: ValueId,
    #[slot(rhs_ty)]
    pub rhs: ValueId,
    #[attr(dialect = "arith.fastmath")]
    pub fastmath: Option<Attribute<'static>>,
    pub result: Type<'static>,
    pub rhs_ty: Type<'static>,
}
