#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `tosa.reshape`: Reshape operator.
///
/// Returns a tensor with the same type/values as the input, with a new shape
/// specified by the shape argument. Reshape may operate on tensors of any rank.
/// No data conversion happens during a reshape operation.
#[mlir::op(
    "tosa.reshape",
    format = "$input1 `,` $shape attr-dict `:` functional-type($input1 $shape, $output)",
    results(output),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        TosaOp,
        TosaResolvableShapeOperands
    ),
    effects(),
    kinds(
        operands = [
            K::Tensor,
            K::Any
        ],
        results = [K::Tensor]
    ),
    types(
        "input1" = Tp::And(&[
            Tp::Tensor,
            Tp::Or(&[
                Tp::And(&[
                    Tp::RankedTensor,
                    Tp::DimsNonZero
                ]),
                Tp::UnrankedTensor
            ])
        ]),
        "shape" = Tp::Dialect("tosa.shape"),
        "output" = Tp::And(&[
            Tp::Tensor,
            Tp::Or(&[
                Tp::And(&[
                    Tp::RankedTensor,
                    Tp::DimsNonZero
                ]),
                Tp::UnrankedTensor
            ])
        ])
    )
)]
pub struct ReshapeOp<'a> {
    #[slot(input1_ty)]
    pub input1: ValueId,
    #[slot(shape_ty)]
    pub shape: ValueId,
    pub input1_ty: Type<'a>,
    #[dtype(strip = "tosa.shape")]
    pub shape_ty: Type<'a>,
    pub output: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept reshape_accept_0 {
            input: r#"func.func @test_reshape_0d_same_s2s_explicit(%arg0: tensor<f32>) -> tensor<f32> {
  %s = tosa.const_shape { values = dense<> : tensor<0xindex> } : () -> !tosa.shape<0>
  %0 = "tosa.reshape"(%arg0, %s) : (tensor<f32>, !tosa.shape<0>) -> tensor<f32>
  return %0 : tensor<f32>
}
"#,
            custom: r#"module {
  func.func @test_reshape_0d_same_s2s_explicit(%arg0: tensor<f32>) -> tensor<f32> {
    %0 = tosa.const_shape  {values = dense<> : tensor<0xindex>} : () -> !tosa.shape<0>
    %1 = tosa.reshape %arg0, %0 : (tensor<f32>, !tosa.shape<0>) -> tensor<f32>
    return %1 : tensor<f32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<f32>) -> tensor<f32>, sym_name = "test_reshape_0d_same_s2s_explicit"}> ({
  ^bb0(%arg0: tensor<f32>):
    %0 = "tosa.const_shape"() <{values = dense<> : tensor<0xindex>}> : () -> !tosa.shape<0>
    %1 = "tosa.reshape"(%arg0, %0) : (tensor<f32>, !tosa.shape<0>) -> tensor<f32>
    "func.return"(%1) : (tensor<f32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept reshape_accept_1 {
            input: r#"func.func @test_reshape_0d_up_s2d_auto(%arg0: tensor<f32>) -> tensor<?xf32> {
  %s = tosa.const_shape { values = dense<-1> : tensor<1xindex> } : () -> !tosa.shape<1>
  %0 = "tosa.reshape"(%arg0, %s) : (tensor<f32>, !tosa.shape<1>) -> tensor<?xf32>
  return %0 : tensor<?xf32>
}
"#,
            custom: r#"module {
  func.func @test_reshape_0d_up_s2d_auto(%arg0: tensor<f32>) -> tensor<?xf32> {
    %0 = tosa.const_shape  {values = dense<-1> : tensor<1xindex>} : () -> !tosa.shape<1>
    %1 = tosa.reshape %arg0, %0 : (tensor<f32>, !tosa.shape<1>) -> tensor<?xf32>
    return %1 : tensor<?xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<f32>) -> tensor<?xf32>, sym_name = "test_reshape_0d_up_s2d_auto"}> ({
  ^bb0(%arg0: tensor<f32>):
    %0 = "tosa.const_shape"() <{values = dense<-1> : tensor<1xindex>}> : () -> !tosa.shape<1>
    %1 = "tosa.reshape"(%arg0, %0) : (tensor<f32>, !tosa.shape<1>) -> tensor<?xf32>
    "func.return"(%1) : (tensor<?xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept reshape_accept_2 {
            input: r#"func.func @test_reshape_0d_up_s2s_auto(%arg0: tensor<f32>) -> tensor<1xf32> {
  %s = tosa.const_shape { values = dense<-1> : tensor<1xindex> } : () -> !tosa.shape<1>
  %0 = "tosa.reshape"(%arg0, %s) : (tensor<f32>, !tosa.shape<1>) -> tensor<1xf32>
  return %0 : tensor<1xf32>
}
"#,
            custom: r#"module {
  func.func @test_reshape_0d_up_s2s_auto(%arg0: tensor<f32>) -> tensor<1xf32> {
    %0 = tosa.const_shape  {values = dense<-1> : tensor<1xindex>} : () -> !tosa.shape<1>
    %1 = tosa.reshape %arg0, %0 : (tensor<f32>, !tosa.shape<1>) -> tensor<1xf32>
    return %1 : tensor<1xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<f32>) -> tensor<1xf32>, sym_name = "test_reshape_0d_up_s2s_auto"}> ({
  ^bb0(%arg0: tensor<f32>):
    %0 = "tosa.const_shape"() <{values = dense<-1> : tensor<1xindex>}> : () -> !tosa.shape<1>
    %1 = "tosa.reshape"(%arg0, %0) : (tensor<f32>, !tosa.shape<1>) -> tensor<1xf32>
    "func.return"(%1) : (tensor<1xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
