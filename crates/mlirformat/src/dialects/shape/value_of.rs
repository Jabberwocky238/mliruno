use super::*;

/// Returns value of a !shape.value_shape operand
#[mlir::op(
    "shape.value_of",
    format = "$arg attr-dict `:` type($result)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, AnyTypeOf<Shape_ValueShapeType>(arg), AnyTypeOf<AnyShaped>(result))
)]
pub struct ValueOfOp {
    pub arg: ValueId,
    pub result: Type<'static>,
}
