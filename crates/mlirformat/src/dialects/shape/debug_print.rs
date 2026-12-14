use super::*;

/// Prints the input shape or size
///
/// TODO：上游手写 parse/print（或用到 custom<..>），这里先只写通用格式（generic_only）
#[mlir::op(
    "shape.debug_print",
    generic_only,
    traits(AnyTypeOf<Shape_ShapeOrSizeType>(input, output))
)]
pub struct DebugPrintOp {
    pub input: ValueId,
    pub output: Type<'static>,
}
