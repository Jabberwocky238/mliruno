use super::*;

/// Splits a shape at a given index
///
/// TODO：上游手写 parse/print（或用到 custom<..>），这里先只写通用格式（generic_only）
#[mlir::op(
    "shape.split_at",
    generic_only,
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, AnyTypeOf<Shape_ShapeOrExtentTensorType>(operand, head, tail), AnyTypeOf<Shape_SizeOrIndexType>(index))
)]
pub struct SplitAtOp {
    pub operand: ValueId,
    pub index: ValueId,
    pub head: Type<'static>,
    pub tail: Type<'static>,
}
