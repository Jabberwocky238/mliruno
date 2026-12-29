use super::*;

use mlircontext::Attr;

#[mlir::op(
    "tosa.rfft2d",
    format = "operands attr-dict `:` functional-type(operands, results)",
    traits(Pure, SameOperandsAndResultElementType, AnyTypeOf<Tosa_Tensor3D>(input_real, output_real, output_imag), BoolAttr(local_bound))
)]
pub struct Rfft2dOp {
    pub input_real: ValueId,
    pub local_bound: Option<Attr>,
    pub output_real: Ty,
    pub output_imag: Ty,
}
