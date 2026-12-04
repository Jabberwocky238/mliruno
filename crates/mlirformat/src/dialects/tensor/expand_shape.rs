#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `tensor.expand_shape`: operation to produce a tensor with a higher rank
///
/// The `tensor.expand_shape` op produces a tensor of higher (or equal)
/// rank than the operand `src` whose dimension sizes are a reassociation of
/// `src`.
///
/// A reassociation is defined as a continuous grouping of dimensions and is
/// represented with an array of DenseI64ArrayAttr attribute. The reassociation
/// maps applied to the result tensor with the higher rank must result in the
/// operand tensor with the smaller rank.
///
/// The representation for the output shape supports a partially-static
/// specification via attributes specified through the `static_output_shape`
/// argument. A special sentinel value `ShapedType::kDynamic` encodes that the
/// corresponding entry has a dynamic value. Both the number of SSA inputs in
/// `output_shape` and the number of `ShapedType::kDynamic` entries in
/// `static_output_shape` match the number of dynamic dimensions in the result
/// type.
///
/// Example:
///
/// ```mlir
/// // Dimension expansion i -> (i', j') and (k) -> (k')
/// %b = tensor.expand_shape %a [[0, 1], [2]] output_shape [%sz0, %sz1, 32]
///     : tensor<?x32xf32> into tensor<?x?x32xf32>
/// ```
#[mlir::op(
    "tensor.expand_shape",
    asm_name = "expanded",
    format = "$src $reassociation `output_shape` custom<DynamicIndexList>($output_shape, $static_output_shape) attr-dict `:` type($src) `into` type($result)",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    ods("static_output_shape" = C::DenseArray {
        elem: Elem::Int(64),
        order: None,
        min: None
    }),
    kinds(results = [K::Tensor]),
    types(
        "src" = Tp::And(&[
            Tp::RankedTensor,
            Tp::Elem(&Tp::Not(&Tp::Token))
        ]),
        "output_shape" = Tp::Index,
        "result" = Tp::And(&[
            Tp::RankedTensor,
            Tp::Elem(&Tp::Not(&Tp::Token))
        ])
    )
)]
pub struct ExpandShapeOp<'a> {
    #[slot(src_ty)]
    pub src: ValueId,
    #[slot(output_shape_ty)]
    pub output_shape: Vec<ValueId>,
    pub reassociation: Attribute<'a>,
    #[attr(dense = "i64")]
    pub static_output_shape: Attribute<'a>,
    pub src_ty: Type<'a>,
    #[dtype(is = index)]
    pub output_shape_ty: Type<'a>,
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept expand_shape_accept_0 {
            input: r#"func.func @expand_shape_rank0_identity_fold(%arg0 : tensor<f32>) -> tensor<f32> {
  %0 = tensor.expand_shape %arg0 [] output_shape [] : tensor<f32> into tensor<f32>
  return %0 : tensor<f32>
}
"#,
            custom: r#"module {
  func.func @expand_shape_rank0_identity_fold(%arg0: tensor<f32>) -> tensor<f32> {
    %expanded = tensor.expand_shape %arg0 [] output_shape [] : tensor<f32> into tensor<f32>
    return %expanded : tensor<f32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<f32>) -> tensor<f32>, sym_name = "expand_shape_rank0_identity_fold"}> ({
  ^bb0(%arg0: tensor<f32>):
    %0 = "tensor.expand_shape"(%arg0) <{reassociation = [], static_output_shape = array<i64>}> : (tensor<f32>) -> tensor<f32>
    "func.return"(%0) : (tensor<f32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept expand_shape_accept_1 {
            input: r#"func.func @expand_shape_identity_fold(%arg0 : tensor<5xf32>) -> tensor<5xf32> {
  %0 = tensor.expand_shape %arg0 [[0]] output_shape [5] : tensor<5xf32> into tensor<5xf32>
  return %0 : tensor<5xf32>
}
"#,
            custom: r#"module {
  func.func @expand_shape_identity_fold(%arg0: tensor<5xf32>) -> tensor<5xf32> {
    %expanded = tensor.expand_shape %arg0 [[0]] output_shape [5] : tensor<5xf32> into tensor<5xf32>
    return %expanded : tensor<5xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<5xf32>) -> tensor<5xf32>, sym_name = "expand_shape_identity_fold"}> ({
  ^bb0(%arg0: tensor<5xf32>):
    %0 = "tensor.expand_shape"(%arg0) <{reassociation = [[0]], static_output_shape = array<i64: 5>}> : (tensor<5xf32>) -> tensor<5xf32>
    "func.return"(%0) : (tensor<5xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept expand_shape_accept_2 {
            input: r#"func.func @fold_expand_shape_from_elements(%arg0: i32) -> tensor<1xi32> {
  %0 = tensor.from_elements %arg0 : tensor<i32>
  %1 = tensor.expand_shape %0 [] output_shape [1] : tensor<i32> into tensor<1xi32>
  return %1 : tensor<1xi32>
}
"#,
            custom: r#"module {
  func.func @fold_expand_shape_from_elements(%arg0: i32) -> tensor<1xi32> {
    %from_elements = tensor.from_elements %arg0 : tensor<i32>
    %expanded = tensor.expand_shape %from_elements [] output_shape [1] : tensor<i32> into tensor<1xi32>
    return %expanded : tensor<1xi32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32) -> tensor<1xi32>, sym_name = "fold_expand_shape_from_elements"}> ({
  ^bb0(%arg0: i32):
    %0 = "tensor.from_elements"(%arg0) : (i32) -> tensor<i32>
    %1 = "tensor.expand_shape"(%0) <{reassociation = [], static_output_shape = array<i64: 1>}> : (tensor<i32>) -> tensor<1xi32>
    "func.return"(%1) : (tensor<1xi32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept expand_shape_cover_0 {
            input: r#"func.func @tensor.expand_shape(%t1: tensor<?x10xf32>, %sz0: index) -> tensor<2x?x10xf32> {
  %0 = tensor.expand_shape %t1 [[0, 1], [2]] output_shape [2, %sz0, 10]
      : tensor<?x10xf32> into tensor<2x?x10xf32>

  return %0 : tensor<2x?x10xf32>
}
"#,
            custom: r#"module {
  func.func @tensor.expand_shape(%arg0: tensor<?x10xf32>, %arg1: index) -> tensor<2x?x10xf32> {
    %expanded = tensor.expand_shape %arg0 [[0, 1], [2]] output_shape [2, %arg1, 10] : tensor<?x10xf32> into tensor<2x?x10xf32>
    return %expanded : tensor<2x?x10xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<?x10xf32>, index) -> tensor<2x?x10xf32>, sym_name = "tensor.expand_shape"}> ({
  ^bb0(%arg0: tensor<?x10xf32>, %arg1: index):
    %0 = "tensor.expand_shape"(%arg0, %arg1) <{reassociation = [[0, 1], [2]], static_output_shape = array<i64: 2, -9223372036854775808, 10>}> : (tensor<?x10xf32>, index) -> tensor<2x?x10xf32>
    "func.return"(%0) : (tensor<2x?x10xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
