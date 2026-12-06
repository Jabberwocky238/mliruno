use super::*;

#[mlir::op(
    "transform.cast",
    format = "$input attr-dict `:` type($input) `to` type($output)",
    results(output),
    traits(TransformEachOpTrait)
)]
pub struct CastOp {
    #[slot(input_ty)]
    pub input: ValueId,
    pub input_ty: Type<'static>,
    pub output: Type<'static>,
}
