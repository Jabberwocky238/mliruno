use super::*;

#[mlir::op(
    "tosa.fft2d",
    format = "operands attr-dict `:` functional-type(operands, results)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, ResultsAreFloatLike, SameOperandsAndResultElementType, SameOperandsAndResultShape, TosaResolvableShapeOperands, AnyTypeOf<Tosa_Tensor3D>(input_real, input_imag, output_real, output_imag), BoolAttr(inverse, local_bound))
)]
pub struct Fft2dOp {
    pub input_real: ValueId,
    pub input_imag: ValueId,
    pub inverse: Attribute<'static>,
    pub local_bound: Option<Attribute<'static>>,
    pub output_real: Type<'static>,
    pub output_imag: Type<'static>,
}
