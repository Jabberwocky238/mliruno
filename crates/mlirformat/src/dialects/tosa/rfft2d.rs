use super::*;

#[mlir::op(
    "tosa.rfft2d",
    format = "operands attr-dict `:` functional-type(operands, results)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, ResultsAreFloatLike, SameOperandsAndResultElementType, TosaResolvableShapeOperands, AnyTypeOf<Tosa_Tensor3D>(input_real, output_real, output_imag), BoolAttr(local_bound))
)]
pub struct Rfft2dOp {
    pub input_real: ValueId,
    pub local_bound: Option<Attribute<'static>>,
    pub output_real: Type<'static>,
    pub output_imag: Type<'static>,
}
