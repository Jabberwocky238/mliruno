#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `shape.to_extent_tensor`: Creates a dimension tensor from a shape
///
/// Converts a shape to a 1D integral tensor of extents. The number of elements
/// in the tensor equals the rank of the shape, and the elements equal the
/// extents of the shape.
///
/// If the shape represents an error, this op's behavior is undefined.
#[mlir::op(
    "shape.to_extent_tensor",
    format = "$input attr-dict `:` type($input) `->` type($result)",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    kinds(results = [K::Tensor]),
    types(
        "input" = Tp::Or(&[
            Tp::Dialect("shape.shape"),
            Tp::And(&[
                Tp::RankedTensor,
                Tp::HasRank,
                Tp::Rank(
                    Cmp::Eq,
                    1
                ),
                Tp::Elem(&Tp::Index)
            ])
        ]),
        "result" = Tp::And(&[
            Tp::Tensor,
            Tp::Elem(&Tp::Index)
        ])
    )
)]
pub struct ToExtentTensorOp<'a> {
    #[slot(input_ty)]
    pub input: ValueId,
    pub input_ty: Type<'a>,
    pub result: Type<'a>,
}


impl<'a> crate::CastOpInterface<'a> for ToExtentTensorOp<'a> {
    fn are_cast_compatible<O: crate::Registry<'a>>(&self, _: &mlircontext::SSA<'a, O>, _: mlircontext::OpId, inputs: &[Type<'a>], outputs: &[Type<'a>]) -> bool {
        crate::cast_one_to_one(inputs, outputs).is_some_and(|(_, o)| matches!(o, Type::Shaped(s) if s.kind == mlircontext::ShapedKind::Tensor && matches!(*s.elem, Type::Index)))
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept to_extent_tensor_accept_0 {
            input: r#"func.func @f() -> tensor<2xindex> {
  %cs = shape.const_shape [0, 1] : !shape.shape
  %0 = shape.to_extent_tensor %cs : !shape.shape -> tensor<2xindex>
  return %0 : tensor<2xindex>
}
"#,
            custom: r#"module {
  func.func @f() -> tensor<2xindex> {
    %0 = shape.const_shape [0, 1] : !shape.shape
    %1 = shape.to_extent_tensor %0 : !shape.shape -> tensor<2xindex>
    return %1 : tensor<2xindex>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> tensor<2xindex>, sym_name = "f"}> ({
    %0 = "shape.const_shape"() <{shape = dense<[0, 1]> : tensor<2xindex>}> : () -> !shape.shape
    %1 = "shape.to_extent_tensor"(%0) : (!shape.shape) -> tensor<2xindex>
    "func.return"(%1) : (tensor<2xindex>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept to_extent_tensor_accept_1 {
            input: r#"func.func @fold_to_extent_tensor_on_tensor(%arg: tensor<?xindex>) -> tensor<?xindex> {
  %0 = shape.to_extent_tensor %arg : tensor<?xindex> -> tensor<?xindex>
  return %0 : tensor<?xindex>
}
"#,
            custom: r#"module {
  func.func @fold_to_extent_tensor_on_tensor(%arg0: tensor<?xindex>) -> tensor<?xindex> {
    %0 = shape.to_extent_tensor %arg0 : tensor<?xindex> -> tensor<?xindex>
    return %0 : tensor<?xindex>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<?xindex>) -> tensor<?xindex>, sym_name = "fold_to_extent_tensor_on_tensor"}> ({
  ^bb0(%arg0: tensor<?xindex>):
    %0 = "shape.to_extent_tensor"(%arg0) : (tensor<?xindex>) -> tensor<?xindex>
    "func.return"(%0) : (tensor<?xindex>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept to_extent_tensor_accept_2 {
            input: r#"func.func @to_extent_tensor(%arg: tensor<?xindex>) -> tensor<3xindex> {
  %casted = shape.to_extent_tensor %arg : tensor<?xindex> -> tensor<3xindex>
  return %casted : tensor<3xindex>
}

func.func @shape_reduce(%shape : tensor<?xindex>) -> index {
  %init = arith.constant 1 : index
  %num_elements = shape.reduce(%shape, %init) : tensor<?xindex> -> index {
    ^bb0(%index : index, %extent : index, %acc: index):
      %new_acc = arith.muli %acc, %extent : index
      shape.yield %new_acc : index
  }
  return %num_elements : index
}
"#,
            custom: r#"module {
  func.func @to_extent_tensor(%arg0: tensor<?xindex>) -> tensor<3xindex> {
    %0 = shape.to_extent_tensor %arg0 : tensor<?xindex> -> tensor<3xindex>
    return %0 : tensor<3xindex>
  }
  func.func @shape_reduce(%arg0: tensor<?xindex>) -> index {
    %c1 = arith.constant 1 : index
    %0 = shape.reduce(%arg0, %c1) : tensor<?xindex> -> index {
    ^bb0(%arg1: index, %arg2: index, %arg3: index):
      %1 = arith.muli %arg3, %arg2 : index
      shape.yield %1 : index
    }
    return %0 : index
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<?xindex>) -> tensor<3xindex>, sym_name = "to_extent_tensor"}> ({
  ^bb0(%arg4: tensor<?xindex>):
    %3 = "shape.to_extent_tensor"(%arg4) : (tensor<?xindex>) -> tensor<3xindex>
    "func.return"(%3) : (tensor<3xindex>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<?xindex>) -> index, sym_name = "shape_reduce"}> ({
  ^bb0(%arg0: tensor<?xindex>):
    %0 = "arith.constant"() <{value = 1 : index}> : () -> index
    %1 = "shape.reduce"(%arg0, %0) ({
    ^bb0(%arg1: index, %arg2: index, %arg3: index):
      %2 = "arith.muli"(%arg3, %arg2) <{overflowFlags = #arith.overflow<none>}> : (index, index) -> index
      "shape.yield"(%2) : (index) -> ()
    }) : (tensor<?xindex>, index) -> index
    "func.return"(%1) : (index) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
