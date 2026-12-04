#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `tosa.rfft2d`: Performs RFFT2D operation on the input.
///
/// Performs a batched 2D real-valued Fast Fourier Transform over the input where
/// the input tensor consists of real values producing complex valued output. The
/// complex output values will be split into the output_real and output_imag
/// tensor arguments. RFFT2D takes advantage of Hermitian symmetry to only
/// calculate the first half of the final output axis. Implementations may choose
/// to skip calculation of the imaginary values at (0,0), (0,W/2), (H/2,0), and
/// (H/2, W/2). If the calculation is skipped, the result at that location must be
/// zero.
///
/// Example:
///
/// ```mlir
///  %ouput_real, %output_imag = tosa.rfft2d %input_real : (tensor<8x16xf32>) -> (tensor<8x9xf32>, tensor<8x9xf32>)
/// ```
#[mlir::op("tosa.rfft2d", format = "$input_real attr-dict `:` functional-type($input_real, $output_real $output_imag)", results(output_real, output_imag), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, ResultsAreFloatLike, SameOperandsAndResultElementType, TosaOp, TosaResolvableShapeOperands), effects(), ods("local_bound" = C::Bool), kinds(operands = [K::Tensor], results = [K::Tensor, K::Tensor]))]
pub struct RFFT2dOp<'a> {
    #[slot(input_real_ty)]
    pub input_real: ValueId,
    #[attr(default = "false", optional)]
    pub local_bound: Option<Attribute<'a>>,
    pub input_real_ty: Type<'a>,
    pub output_real: Type<'a>,
    pub output_imag: Type<'a>,
}
