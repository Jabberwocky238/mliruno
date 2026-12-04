#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.Tosa.RFFT2D`: Performs RFFT2D operation on the input.
///
/// Performs a batched 2D real-valued Fast Fourier Transform over the input where
/// the input tensor consists of real values producing complex valued output. The
/// complex output values will be split into the output_real and output_imag
/// tensor arguments. This operator takes advantage of Hermitian symmetry to only
/// calculate the first half of the final output axis. Implementations may choose
/// to skip calculation of the imaginary values at (0,0), (0,W/2), (H/2,0), and
/// (H/2, W/2). If the calculation is skipped, the result at that location must be
/// zero.
///
/// References:
///   * https://github.khronos.org/SPIRV-Registry/extended/TOSA.001000.1.html#_rfft2d
///   * https://www.mlplatform.org/tosa/tosa_spec_1_0_1.html#_rfft2d
///
/// #### Example:
/// ```mlir
/// %0 = spirv.Tosa.RFFT2D local_bound = false, %input_real : !spirv.arm.tensor<1x32x32xf32> -> !spirv.struct<(!spirv.arm.tensor<1x32x17xf32>, !spirv.arm.tensor<1x32x17xf32>)>
/// %1 = spirv.CompositeExtract %0[0 : i32] : !spirv.struct<(!spirv.arm.tensor<1x32x17xf32>, !spirv.arm.tensor<1x32x17xf32>)>
/// %2 = spirv.CompositeExtract %0[1 : i32] : !spirv.struct<(!spirv.arm.tensor<1x32x17xf32>, !spirv.arm.tensor<1x32x17xf32>)>
/// ```
#[mlir::op(
    "spirv.Tosa.RFFT2D",
    format = "`local_bound` `=` $local_bound `,` $input_real attr-dict `:` qualified(type($input_real)) `->` qualified(type($output))",
    results(output),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    ods("local_bound" = C::Bool),
    types(
        "input_real" = Tp::And(&[
            Tp::Dialect("spirv.arm.tensor"),
            Tp::HasRank,
            Tp::Rank(
                Cmp::Eq,
                3
            ),
            Tp::Elem(&Tp::Float(FloatKind::F32))
        ]),
        "output" = Tp::Dialect("spirv.struct")
    )
)]
pub struct TosaRFFT2DOp<'a> {
    #[slot(input_real_ty)]
    pub input_real: ValueId,
    pub local_bound: Attribute<'a>,
    pub input_real_ty: Type<'a>,
    pub output: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept tosa_rfft2d_doc {
            input: r#"spirv.ARM.Graph @g(%input_real: !spirv.arm.tensor<1x32x32xf32>) -> !spirv.arm.tensor<1x32x17xf32> {
  %0 = spirv.Tosa.RFFT2D local_bound = false, %input_real : !spirv.arm.tensor<1x32x32xf32> -> !spirv.struct<(!spirv.arm.tensor<1x32x17xf32>, !spirv.arm.tensor<1x32x17xf32>)>
  %1 = spirv.CompositeExtract %0[0 : i32] : !spirv.struct<(!spirv.arm.tensor<1x32x17xf32>, !spirv.arm.tensor<1x32x17xf32>)>
  %2 = spirv.CompositeExtract %0[1 : i32] : !spirv.struct<(!spirv.arm.tensor<1x32x17xf32>, !spirv.arm.tensor<1x32x17xf32>)>
  spirv.ARM.GraphOutputs %2 : !spirv.arm.tensor<1x32x17xf32>
}
"#,
            custom: r#"module {
  spirv.ARM.Graph @g(%arg0: !spirv.arm.tensor<1x32x32xf32>) -> !spirv.arm.tensor<1x32x17xf32> {
    %0 = spirv.Tosa.RFFT2D local_bound = false, %arg0 : !spirv.arm.tensor<1x32x32xf32> -> !spirv.struct<(!spirv.arm.tensor<1x32x17xf32>, !spirv.arm.tensor<1x32x17xf32>)>
    %1 = spirv.CompositeExtract %0[0 : i32] : !spirv.struct<(!spirv.arm.tensor<1x32x17xf32>, !spirv.arm.tensor<1x32x17xf32>)>
    %2 = spirv.CompositeExtract %0[1 : i32] : !spirv.struct<(!spirv.arm.tensor<1x32x17xf32>, !spirv.arm.tensor<1x32x17xf32>)>
    spirv.ARM.GraphOutputs %2 : !spirv.arm.tensor<1x32x17xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.ARM.Graph"() <{function_type = (!spirv.arm.tensor<1x32x32xf32>) -> !spirv.arm.tensor<1x32x17xf32>, sym_name = "g"}> ({
  ^bb0(%arg0: !spirv.arm.tensor<1x32x32xf32>):
    %0 = "spirv.Tosa.RFFT2D"(%arg0) <{local_bound = false}> : (!spirv.arm.tensor<1x32x32xf32>) -> !spirv.struct<(!spirv.arm.tensor<1x32x17xf32>, !spirv.arm.tensor<1x32x17xf32>)>
    %1 = "spirv.CompositeExtract"(%0) <{indices = [0 : i32]}> : (!spirv.struct<(!spirv.arm.tensor<1x32x17xf32>, !spirv.arm.tensor<1x32x17xf32>)>) -> !spirv.arm.tensor<1x32x17xf32>
    %2 = "spirv.CompositeExtract"(%0) <{indices = [1 : i32]}> : (!spirv.struct<(!spirv.arm.tensor<1x32x17xf32>, !spirv.arm.tensor<1x32x17xf32>)>) -> !spirv.arm.tensor<1x32x17xf32>
    "spirv.ARM.GraphOutputs"(%2) : (!spirv.arm.tensor<1x32x17xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
