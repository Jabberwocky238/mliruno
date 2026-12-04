#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `tosa.fft2d`: Performs FFT2D operation on the input.
///
/// Performs a batched complex 2D Fast Fourier Transform over the input. The
/// complex input values are constructed from the corresponding values in the
/// input_real and input_imag tensors. The resulting values in the output are
/// split into the output_real and output_imag tensors. No normalization is
/// applied on either the forward or inverse versions of the operation.
///
/// Example:
///
/// ```mlir
///  %output_real, %output_imag = tosa.fft2d %input_real, %input_imag : (tensor<8x9xf32>, tensor<8x9xf32>) -> (tensor<8x9xf32>, tensor<8x9xf32>)
/// ```
#[mlir::op("tosa.fft2d", format = "$input_real `,` $input_imag attr-dict `:` functional-type($input_real $input_imag, $output_real $output_imag)", results(output_real, output_imag), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, ResultsAreFloatLike, SameOperandsAndResultElementType, SameOperandsAndResultShape, TosaOp, TosaResolvableShapeOperands), effects(), ods("inverse" = C::Bool, "local_bound" = C::Bool), kinds(operands = [K::Tensor, K::Tensor], results = [K::Tensor, K::Tensor]))]
pub struct FFT2dOp<'a> {
    #[slot(input_real_ty)]
    pub input_real: ValueId,
    #[slot(input_imag_ty)]
    pub input_imag: ValueId,
    pub inverse: Attribute<'a>,
    #[attr(default = "false", optional)]
    pub local_bound: Option<Attribute<'a>>,
    pub input_real_ty: Type<'a>,
    pub input_imag_ty: Type<'a>,
    pub output_real: Type<'a>,
    pub output_imag: Type<'a>,
}
