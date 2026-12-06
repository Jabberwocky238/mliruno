use super::*;

#[mlir::op(
    "complex.bitcast",
    format = "$operand attr-dict `:` type($operand) `to` type($result)",
    results(result),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct BitcastOp {
    #[slot(in_ty)]
    pub operand: ValueId,
    pub in_ty: Type<'static>,
    pub result: Type<'static>,
}
