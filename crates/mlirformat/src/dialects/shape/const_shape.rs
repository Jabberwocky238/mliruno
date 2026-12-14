use super::*;

/// Creates a constant shape or extent tensor
///
/// TODO：上游手写 parse/print（或用到 custom<..>），这里先只写通用格式（generic_only）
#[mlir::op(
    "shape.const_shape",
    generic_only,
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, ConstantLike, NoMemoryEffect, AnyAttrOf<(IndexElementsAttr,)>(shape), AnyTypeOf<Shape_ShapeOrExtentTensorType>(result))
)]
pub struct ConstShapeOp {
    pub shape: Attribute<'static>,
    pub result: Type<'static>,
}
