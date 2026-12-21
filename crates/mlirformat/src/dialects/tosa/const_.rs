use super::*;

#[mlir::op(
    "tosa.const",
    generic_only,
    traits(Pure, ConstantLike, AnyTypeOf<Tosa_Tensor>(output))
)]
pub struct ConstOp {
    pub values: Attribute<'static>,
    pub output: Ty,
}
