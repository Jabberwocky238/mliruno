use super::*;

#[mlir::op(
    "tosa.rfft2d",
    format = "operands attr-dict `:` functional-type(operands, results)",
    results(output_real, output_imag),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, ResultsAreFloatLike, SameOperandsAndResultElementType, TosaResolvableShapeOperands)
)]
pub struct Rfft2dOp {
    #[slot(input_real_ty)]
    pub input_real: ValueId,
    pub local_bound: Option<Attribute<'static>>,
    pub input_real_ty: Type<'static>,
    pub output_real: Type<'static>,
    pub output_imag: Type<'static>,
}
