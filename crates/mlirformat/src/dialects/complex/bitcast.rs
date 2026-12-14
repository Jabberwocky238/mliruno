use super::*;

#[mlir::op(
    "complex.bitcast",
    format = "$operand attr-dict `:` type($operand) `to` type($result)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, AnyType(operand, result), ComplexBitcast(operand, result))
)]
pub struct BitcastOp {
    pub operand: ValueId,
    pub result: Type<'static>,
}
