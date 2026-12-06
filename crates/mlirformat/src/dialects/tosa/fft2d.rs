use super::*;

#[mlir::op(
    "tosa.fft2d",
    format = "operands attr-dict `:` functional-type(operands, results)",
    results(output_real, output_imag),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, ResultsAreFloatLike, SameOperandsAndResultElementType, SameOperandsAndResultShape, TosaResolvableShapeOperands)
)]
pub struct Fft2dOp {
    #[slot(input_real_ty)]
    pub input_real: ValueId,
    #[slot(input_imag_ty)]
    pub input_imag: ValueId,
    pub inverse: Attribute<'static>,
    pub local_bound: Option<Attribute<'static>>,
    pub input_real_ty: Type<'static>,
    pub input_imag_ty: Type<'static>,
    pub output_real: Type<'static>,
    pub output_imag: Type<'static>,
}
