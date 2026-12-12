use super::*;

/// Returns ValueShape with given shape
#[mlir::op(
    "shape.with_shape",
    format = "operands attr-dict `:` type($operand) `,` type($shape)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct WithOp {
    pub operand: ValueId,
    pub shape: ValueId,
    pub result: Type<'static>,
}
