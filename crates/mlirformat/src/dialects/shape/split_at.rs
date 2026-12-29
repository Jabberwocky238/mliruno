use super::*;

/// Splits a shape at a given index
///
/// TODO：上游手写 parse/print（或用到 custom<..>），这里先只写通用格式
#[mlir::op(
    "shape.split_at",
    traits(Pure, AnyTypeOf<Shape_ShapeOrExtentTensorType>(operand, head, tail), AnyTypeOf<Shape_SizeOrIndexType>(index))
)]
pub struct SplitAtOp {
    pub operand: ValueId,
    pub index: ValueId,
    pub head: Ty,
    pub tail: Ty,
}

// 没有 custom 形式
impl crate::IRParse<'_> for SplitAtOp {}

impl crate::IRPrint for SplitAtOp {
    const PRINT: Option<crate::PrintFn<Self>> = None;
    const RESULT_NAMES: Option<crate::ResultNamesFn<Self>> = Some(Self::__result_names);
}
