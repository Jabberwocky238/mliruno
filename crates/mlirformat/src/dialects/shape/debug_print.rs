use super::*;

/// Prints the input shape or size
///
/// TODO：上游手写 parse/print（或用到 custom<..>），这里先只写通用格式
#[mlir::op(
    "shape.debug_print",
    traits(AnyTypeOf<Shape_ShapeOrSizeType>(input, output))
)]
pub struct DebugPrintOp {
    pub input: ValueId,
    pub output: Ty,
}

// 没有 custom 形式
impl crate::IRParse<'_> for DebugPrintOp {}

impl crate::IRPrint for DebugPrintOp {
    const PRINT: Option<crate::PrintFn<Self>> = None;
}
