use super::*;

/// Returns the least general shape or size of its operands
#[mlir::op(
    "shape.meet",
    format = "$arg0 `,` $arg1 (`,` `error` `=` $error^)? attr-dict `:` type($arg0) `,` type($arg1) `->` type($result)",
    traits(IsCommutative, AnyTypeOf<Shape_AnyShapeOrSizeType>(arg0, arg1, result))
)]
pub struct MeetOp {
    pub arg0: ValueId,
    pub arg1: ValueId,
    pub error: Option<String>,
    pub result: Type<'static>,
}
