use super::*;

use mlircontext::Attr;

/// Creates a constant shape or extent tensor
///
/// TODO：上游手写 parse/print（或用到 custom<..>），这里先只写通用格式
#[mlir::op(
    "shape.const_shape",
    traits(Pure, ConstantLike, AnyAttrOf<(IndexElementsAttr,)>(shape), AnyTypeOf<Shape_ShapeOrExtentTensorType>(result))
)]
pub struct ConstShapeOp {
    pub shape: Attr,
    pub result: Ty,
}

// 没有 custom 形式
impl crate::IRParse<'_> for ConstShapeOp {}

impl crate::IRPrint for ConstShapeOp {
    const PRINT: Option<crate::PrintFn<Self>> = None;
}
