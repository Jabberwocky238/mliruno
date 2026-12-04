#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.Tosa.FFT2D`: Performs FFT2D operation on the input.
///
/// Performs a batched complex 2D Fast Fourier Transform over the input. The
/// complex input values are constructed from the corresponding values in the
/// input_real and input_imag tensors. The resulting values in the output are
/// split into the output_real and output_imag tensors. No normalization is
/// applied on either the forward or inverse versions of the operation.
///
/// References:
///   * https://github.khronos.org/SPIRV-Registry/extended/TOSA.001000.1.html#_fft2d
///   * https://www.mlplatform.org/tosa/tosa_spec_1_0_1.html#_fft2d
///
/// #### Example:
/// ```mlir
/// %0 = spirv.Tosa.FFT2D inverse = true, local_bound = false, %input_real, %input_imag : !spirv.arm.tensor<1x32x32xf32>, !spirv.arm.tensor<1x32x32xf32> -> !spirv.struct<(!spirv.arm.tensor<1x32x32xf32>, !spirv.arm.tensor<1x32x32xf32>)>
/// %1 = spirv.CompositeExtract %0[0 : i32] : !spirv.struct<(!spirv.arm.tensor<1x32x32xf32>, !spirv.arm.tensor<1x32x32xf32>)>
/// %2 = spirv.CompositeExtract %0[1 : i32] : !spirv.struct<(!spirv.arm.tensor<1x32x32xf32>, !spirv.arm.tensor<1x32x32xf32>)>
/// ```
#[mlir::op("spirv.Tosa.FFT2D", format = "`inverse` `=` $inverse `,` `local_bound` `=` $local_bound `,` $input_real `,` $input_imag attr-dict `:` qualified(type($input_real)) `,` qualified(type($input_imag)) `->` qualified(type($output))", results(output), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), ods("inverse" = C::Bool, "local_bound" = C::Bool))]
pub struct TosaFFT2DOp<'a> {
    #[slot(input_real_ty)]
    pub input_real: ValueId,
    #[slot(input_imag_ty)]
    pub input_imag: ValueId,
    pub inverse: Attribute<'a>,
    pub local_bound: Attribute<'a>,
    pub input_real_ty: Type<'a>,
    pub input_imag_ty: Type<'a>,
    pub output: Type<'a>,
}
