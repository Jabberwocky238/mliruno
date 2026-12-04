#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `tensor.reshape`: tensor reshape operation
///
/// The `reshape` operation converts a tensor from one type to an equivalent
/// type with a provided shape. The source and destination types are compatible
/// if both have the same element type, same number of elements. The following
/// combinations are possible:
///
/// a. Source type is ranked or unranked. Shape argument has static size.
/// Result type is ranked.
///
/// ```mlir
/// // Reshape statically-shaped tensor.
/// %dst = tensor.reshape %src(%shape)
///          : (tensor<4x1xf32>, tensor<1xi32>) -> tensor<4xf32>
/// %dst0 = tensor.reshape %src(%shape0)
///          : (tensor<4x1xf32>, tensor<2xi32>) -> tensor<2x2xf32>
/// // Flatten unranked tensor.
/// %dst = tensor.reshape %src(%shape)
///          : (tensor<*xf32>, tensor<1xi32>) -> tensor<?xf32>
/// ```
///
/// b. Source type is ranked or unranked. Shape argument has dynamic size.
/// Result type is unranked.
///
/// ```mlir
/// // Reshape dynamically-shaped 1D tensor.
/// %dst = tensor.reshape %src(%shape)
///          : (tensor<?xf32>, tensor<?xi32>) -> tensor<*xf32>
/// // Reshape unranked tensor.
/// %dst = tensor.reshape %src(%shape)
///          : (tensor<*xf32>, tensor<?xi32>) -> tensor<*xf32>
/// ```
#[mlir::op(
    "tensor.reshape",
    asm_name = "reshape",
    format = "$source `(` $shape `)` attr-dict `:` functional-type($source $shape, $result)",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    kinds(
        operands = [
            K::Tensor,
            K::Tensor
        ],
        results = [K::Tensor]
    ),
    types(
        "source" = Tp::And(&[
            Tp::Tensor,
            Tp::Elem(&Tp::Not(&Tp::Token))
        ]),
        "shape" = Tp::And(&[
            Tp::RankedTensor,
            Tp::HasRank,
            Tp::Rank(
                Cmp::Eq,
                1
            ),
            Tp::Elem(&Tp::Or(&[
                Tp::Int(
                    None,
                    Some(Sign::Signless)
                ),
                Tp::Index
            ]))
        ]),
        "result" = Tp::And(&[
            Tp::Tensor,
            Tp::Elem(&Tp::Not(&Tp::Token))
        ])
    )
)]
pub struct ReshapeOp<'a> {
    #[slot(source_ty)]
    pub source: ValueId,
    #[slot(shape_ty)]
    pub shape: ValueId,
    pub source_ty: Type<'a>,
    pub shape_ty: Type<'a>,
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept reshape_accept_0 {
            input: r#"func.func @fold_reshape_0d(%input: tensor<f32>, %shape: tensor<0xindex>) -> tensor<f32> {
  %0 = tensor.reshape %input(%shape) : (tensor<f32>, tensor<0xindex>) -> tensor<f32>
  return %0 : tensor<f32>
}
"#,
            custom: r#"module {
  func.func @fold_reshape_0d(%arg0: tensor<f32>, %arg1: tensor<0xindex>) -> tensor<f32> {
    %reshape = tensor.reshape %arg0(%arg1) : (tensor<f32>, tensor<0xindex>) -> tensor<f32>
    return %reshape : tensor<f32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<f32>, tensor<0xindex>) -> tensor<f32>, sym_name = "fold_reshape_0d"}> ({
  ^bb0(%arg0: tensor<f32>, %arg1: tensor<0xindex>):
    %0 = "tensor.reshape"(%arg0, %arg1) : (tensor<f32>, tensor<0xindex>) -> tensor<f32>
    "func.return"(%0) : (tensor<f32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept reshape_accept_1 {
            input: r#"func.func @fold_reshape_1d(%input: tensor<?xf32>, %shape: tensor<1xindex>) -> tensor<?xf32> {
  %0 = tensor.reshape %input(%shape) : (tensor<?xf32>, tensor<1xindex>) -> tensor<?xf32>
  return %0 : tensor<?xf32>
}
"#,
            custom: r#"module {
  func.func @fold_reshape_1d(%arg0: tensor<?xf32>, %arg1: tensor<1xindex>) -> tensor<?xf32> {
    %reshape = tensor.reshape %arg0(%arg1) : (tensor<?xf32>, tensor<1xindex>) -> tensor<?xf32>
    return %reshape : tensor<?xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<?xf32>, tensor<1xindex>) -> tensor<?xf32>, sym_name = "fold_reshape_1d"}> ({
  ^bb0(%arg0: tensor<?xf32>, %arg1: tensor<1xindex>):
    %0 = "tensor.reshape"(%arg0, %arg1) : (tensor<?xf32>, tensor<1xindex>) -> tensor<?xf32>
    "func.return"(%0) : (tensor<?xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept reshape_accept_2 {
            input: r#"func.func @test_tensor_reshape_unranked(%src: tensor<*xf32>, %shape: tensor<1xi32>) -> tensor<?xf32> {
  %dst = tensor.reshape %src(%shape)
         : (tensor<*xf32>, tensor<1xi32>) -> tensor<?xf32>
  return %dst : tensor<?xf32>
}
"#,
            custom: r#"module {
  func.func @test_tensor_reshape_unranked(%arg0: tensor<*xf32>, %arg1: tensor<1xi32>) -> tensor<?xf32> {
    %reshape = tensor.reshape %arg0(%arg1) : (tensor<*xf32>, tensor<1xi32>) -> tensor<?xf32>
    return %reshape : tensor<?xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<*xf32>, tensor<1xi32>) -> tensor<?xf32>, sym_name = "test_tensor_reshape_unranked"}> ({
  ^bb0(%arg0: tensor<*xf32>, %arg1: tensor<1xi32>):
    %0 = "tensor.reshape"(%arg0, %arg1) : (tensor<*xf32>, tensor<1xi32>) -> tensor<?xf32>
    "func.return"(%0) : (tensor<?xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
