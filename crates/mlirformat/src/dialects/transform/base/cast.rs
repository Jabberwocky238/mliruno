use super::*;

#[mlir::op(
    "transform.cast",
    format = "$input attr-dict `:` type($input) `to` type($output)",
    traits(TransformOpInterface, TransformEachOpTrait, TransformHandleTypeInterface(input), TransformHandleTypeInterface(output))
)]
pub struct CastOp {
    pub input: ValueId,
    pub output: Type<'static>,
}
