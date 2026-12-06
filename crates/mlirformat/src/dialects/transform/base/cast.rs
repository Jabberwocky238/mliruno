use super::*;

#[mlir::op(
    "transform.cast",
    format = "$input attr-dict `:` type($input) `to` type($output)",
    traits(TransformEachOpTrait)
)]
pub struct CastOp {
    pub input: ValueId,
    pub output: Type<'static>,
}
