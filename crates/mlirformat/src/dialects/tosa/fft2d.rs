use super::*;

use mlircontext::Attr;

#[mlir::op(
    "tosa.fft2d",
    format = "operands attr-dict `:` functional-type(operands, results)",
    traits(Pure, SameOperandsAndResultElementType, SameOperandsAndResultShape, AnyTypeOf<Tosa_Tensor3D>(input_real, input_imag, output_real, output_imag), BoolAttr(inverse, local_bound))
)]
pub struct Fft2dOp {
    pub input_real: ValueId,
    pub input_imag: ValueId,
    pub inverse: Attr,
    pub local_bound: Option<Attr>,
    pub output_real: Ty,
    pub output_imag: Ty,
}
