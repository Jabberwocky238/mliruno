#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `tensor.collapse_shape`: operation to produce a tensor with a smaller rank
///
/// The `tensor.collapse_shape` op produces a new tensor of lower (or equal)
/// rank whose dimension sizes are a reassociation of the original `src` dimensions.
///
/// A reassociation is defined as a continuous grouping of dimensions and is
/// represented by an array of DenseI64ArrayAttr attribute. The reassociation
/// maps are applied to the operand shape to obtain the result shape.
///
///
/// Example:
///
/// ```mlir
/// // Dimension collapse (i, j) -> i' and k -> k'
/// %b = tensor.collapse_shape %a [[0, 1], [2]]
///     : tensor<?x?x?xf32> into tensor<?x?xf32>
/// ```
#[mlir::op(
    "tensor.collapse_shape",
    asm_name = "collapsed",
    format = "$src $reassociation attr-dict `:` type($src) `into` type($result)",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    kinds(
        operands = [K::Tensor],
        results = [K::Tensor]
    ),
    types(
        "src" = Tp::And(&[
            Tp::RankedTensor,
            Tp::Elem(&Tp::Not(&Tp::Token))
        ]),
        "result" = Tp::And(&[
            Tp::RankedTensor,
            Tp::Elem(&Tp::Not(&Tp::Token))
        ])
    )
)]
pub struct CollapseShapeOp<'a> {
    #[slot(src_ty)]
    pub src: ValueId,
    pub reassociation: Attribute<'a>,
    pub src_ty: Type<'a>,
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept collapse_shape_accept_0 {
            input: r#"func.func @collapse_shape_rank0_identity_fold(%arg0 : tensor<f32>) -> tensor<f32> {
  %0 = tensor.collapse_shape %arg0 [] : tensor<f32> into tensor<f32>
  return %0 : tensor<f32>
}
"#,
            custom: r#"module {
  func.func @collapse_shape_rank0_identity_fold(%arg0: tensor<f32>) -> tensor<f32> {
    %collapsed = tensor.collapse_shape %arg0 [] : tensor<f32> into tensor<f32>
    return %collapsed : tensor<f32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<f32>) -> tensor<f32>, sym_name = "collapse_shape_rank0_identity_fold"}> ({
  ^bb0(%arg0: tensor<f32>):
    %0 = "tensor.collapse_shape"(%arg0) <{reassociation = []}> : (tensor<f32>) -> tensor<f32>
    "func.return"(%0) : (tensor<f32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept collapse_shape_accept_1 {
            input: r#"func.func @tensor.collapse_shape_to_scalar(%t1: tensor<1x1x1xf32>) -> tensor<f32> {
  %0 = tensor.collapse_shape %t1 []
      : tensor<1x1x1xf32> into tensor<f32>

  return %0 : tensor<f32>
}
"#,
            custom: r#"module {
  func.func @tensor.collapse_shape_to_scalar(%arg0: tensor<1x1x1xf32>) -> tensor<f32> {
    %collapsed = tensor.collapse_shape %arg0 [] : tensor<1x1x1xf32> into tensor<f32>
    return %collapsed : tensor<f32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<1x1x1xf32>) -> tensor<f32>, sym_name = "tensor.collapse_shape_to_scalar"}> ({
  ^bb0(%arg0: tensor<1x1x1xf32>):
    %0 = "tensor.collapse_shape"(%arg0) <{reassociation = []}> : (tensor<1x1x1xf32>) -> tensor<f32>
    "func.return"(%0) : (tensor<f32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept collapse_shape_accept_2 {
            input: r#"func.func @collapse_shape_identity_fold(%arg0 : tensor<5x4xf32>) -> tensor<5x4xf32> {
  %0 = tensor.collapse_shape %arg0 [[0], [1]] : tensor<5x4xf32> into tensor<5x4xf32>
  return %0 : tensor<5x4xf32>
}
"#,
            custom: r#"module {
  func.func @collapse_shape_identity_fold(%arg0: tensor<5x4xf32>) -> tensor<5x4xf32> {
    %collapsed = tensor.collapse_shape %arg0 [[0], [1]] : tensor<5x4xf32> into tensor<5x4xf32>
    return %collapsed : tensor<5x4xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<5x4xf32>) -> tensor<5x4xf32>, sym_name = "collapse_shape_identity_fold"}> ({
  ^bb0(%arg0: tensor<5x4xf32>):
    %0 = "tensor.collapse_shape"(%arg0) <{reassociation = [[0], [1]]}> : (tensor<5x4xf32>) -> tensor<5x4xf32>
    "func.return"(%0) : (tensor<5x4xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
