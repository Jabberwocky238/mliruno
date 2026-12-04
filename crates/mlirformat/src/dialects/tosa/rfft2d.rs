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
#[mlir::op(
    "tosa.rfft2d",
    format = "$input_real attr-dict `:` functional-type($input_real, $output_real $output_imag)",
    results(
        output_real,
        output_imag
    ),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        ResultsAreFloatLike,
        SameOperandsAndResultElementType,
        TosaOp,
        TosaResolvableShapeOperands
    ),
    effects(),
    ods("local_bound" = C::Bool),
    kinds(
        operands = [K::Tensor],
        results = [
            K::Tensor,
            K::Tensor
        ]
    ),
    types(
        "input_real" = Tp::Or(&[
            Tp::UnrankedTensor,
            Tp::And(&[
                Tp::RankedTensor,
                Tp::DimsNonZero,
                Tp::HasRank,
                Tp::Rank(
                    Cmp::Eq,
                    3
                )
            ])
        ]),
        "output_real" = Tp::Or(&[
            Tp::UnrankedTensor,
            Tp::And(&[
                Tp::RankedTensor,
                Tp::DimsNonZero,
                Tp::HasRank,
                Tp::Rank(
                    Cmp::Eq,
                    3
                )
            ])
        ]),
        "output_imag" = Tp::Or(&[
            Tp::UnrankedTensor,
            Tp::And(&[
                Tp::RankedTensor,
                Tp::DimsNonZero,
                Tp::HasRank,
                Tp::Rank(
                    Cmp::Eq,
                    3
                )
            ])
        ])
    )
)]
pub struct RFFT2dOp<'a> {
    #[slot(input_real_ty)]
    pub input_real: ValueId,
    #[attr(default = "false", optional)]
    pub local_bound: Option<Attribute<'a>>,
    pub input_real_ty: Type<'a>,
    pub output_real: Type<'a>,
    pub output_imag: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept rfft2d_accept_0 {
            input: r#"func.func @test_rfft2d_width1(%arg0: tensor<1x1x1xf32>) -> (tensor<1x1x1xf32>, tensor<1x1x1xf32>) {
  %0, %1 = tosa.rfft2d %arg0 : (tensor<1x1x1xf32>) -> (tensor<1x1x1xf32>, tensor<1x1x1xf32>)
  return %0, %1 : tensor<1x1x1xf32>, tensor<1x1x1xf32>
}
"#,
            custom: r#"module {
  func.func @test_rfft2d_width1(%arg0: tensor<1x1x1xf32>) -> (tensor<1x1x1xf32>, tensor<1x1x1xf32>) {
    %output_real, %output_imag = tosa.rfft2d %arg0 : (tensor<1x1x1xf32>) -> (tensor<1x1x1xf32>, tensor<1x1x1xf32>)
    return %output_real, %output_imag : tensor<1x1x1xf32>, tensor<1x1x1xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<1x1x1xf32>) -> (tensor<1x1x1xf32>, tensor<1x1x1xf32>), sym_name = "test_rfft2d_width1"}> ({
  ^bb0(%arg0: tensor<1x1x1xf32>):
    %0:2 = "tosa.rfft2d"(%arg0) : (tensor<1x1x1xf32>) -> (tensor<1x1x1xf32>, tensor<1x1x1xf32>)
    "func.return"(%0#0, %0#1) : (tensor<1x1x1xf32>, tensor<1x1x1xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept rfft2d_accept_1 {
            input: r#"func.func @test_rfft2d(%arg0: tensor<13x8x16xf32>) -> (tensor<13x8x9xf32>, tensor<13x8x9xf32>) {
  %0, %1 = tosa.rfft2d %arg0 : (tensor<13x8x16xf32>) -> (tensor<13x8x9xf32>, tensor<13x8x9xf32>)
  return %0, %1 : tensor<13x8x9xf32>, tensor<13x8x9xf32>
}
"#,
            custom: r#"module {
  func.func @test_rfft2d(%arg0: tensor<13x8x16xf32>) -> (tensor<13x8x9xf32>, tensor<13x8x9xf32>) {
    %output_real, %output_imag = tosa.rfft2d %arg0 : (tensor<13x8x16xf32>) -> (tensor<13x8x9xf32>, tensor<13x8x9xf32>)
    return %output_real, %output_imag : tensor<13x8x9xf32>, tensor<13x8x9xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<13x8x16xf32>) -> (tensor<13x8x9xf32>, tensor<13x8x9xf32>), sym_name = "test_rfft2d"}> ({
  ^bb0(%arg0: tensor<13x8x16xf32>):
    %0:2 = "tosa.rfft2d"(%arg0) : (tensor<13x8x16xf32>) -> (tensor<13x8x9xf32>, tensor<13x8x9xf32>)
    "func.return"(%0#0, %0#1) : (tensor<13x8x9xf32>, tensor<13x8x9xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept rfft2d_accept_2 {
            input: r#"func.func @test_rfft2d_with_local_bound(%arg0: tensor<13x8x16xf32>) -> (tensor<13x8x9xf32>, tensor<13x8x9xf32>) {
  %0, %1 = tosa.rfft2d %arg0 {local_bound = true} : (tensor<13x8x16xf32>) -> (tensor<13x8x9xf32>, tensor<13x8x9xf32>)
  return %0, %1 : tensor<13x8x9xf32>, tensor<13x8x9xf32>
}
"#,
            custom: r#"module {
  func.func @test_rfft2d_with_local_bound(%arg0: tensor<13x8x16xf32>) -> (tensor<13x8x9xf32>, tensor<13x8x9xf32>) {
    %output_real, %output_imag = tosa.rfft2d %arg0 {local_bound = true} : (tensor<13x8x16xf32>) -> (tensor<13x8x9xf32>, tensor<13x8x9xf32>)
    return %output_real, %output_imag : tensor<13x8x9xf32>, tensor<13x8x9xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<13x8x16xf32>) -> (tensor<13x8x9xf32>, tensor<13x8x9xf32>), sym_name = "test_rfft2d_with_local_bound"}> ({
  ^bb0(%arg0: tensor<13x8x16xf32>):
    %0:2 = "tosa.rfft2d"(%arg0) <{local_bound = true}> : (tensor<13x8x16xf32>) -> (tensor<13x8x9xf32>, tensor<13x8x9xf32>)
    "func.return"(%0#0, %0#1) : (tensor<13x8x9xf32>, tensor<13x8x9xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
