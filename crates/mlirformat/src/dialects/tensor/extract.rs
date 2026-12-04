#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `tensor.extract`: element extraction operation
///
/// The `tensor.extract` op reads a ranked tensor and returns one element as
/// specified by the given indices. The result of the op is a value with the
/// same type as the elements of the tensor. The arity of indices must match
/// the rank of the accessed value. All indices should all be of `index` type.
///
/// Example:
///
/// ```mlir
/// %4 = tensor.extract %t[%1, %2] : tensor<4x4xi32>
/// %5 = tensor.extract %rt[%1, %2] : tensor<?x?xi32>
/// ```
#[mlir::op(
    "tensor.extract",
    asm_name = "extracted",
    format = "$tensor `[` $indices `]` attr-dict `:` type($tensor)",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    types(
        "tensor" = Tp::And(&[
            Tp::RankedTensor,
            Tp::Elem(&Tp::Not(&Tp::Token))
        ]),
        "indices" = Tp::Index,
        "result" = Tp::Not(&Tp::Token)
    ),
    matches("result type matches element type of tensor" = With(
        "tensor",
        "result",
        Xf::Elem
    ))
)]
pub struct ExtractOp<'a> {
    #[slot(tensor_ty)]
    pub tensor: ValueId,
    #[slot(indices_ty)]
    pub indices: Vec<ValueId>,
    pub tensor_ty: Type<'a>,
    #[dtype(is = index)]
    pub indices_ty: Type<'a>,
    #[dtype(el = tensor_ty)]
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept extract_accept_0 {
            input: r#"func.func @extract(%arg0: tensor<?x?x?xf32>, %arg1: index) {
  %0 = tensor.extract %arg0[%arg1, %arg1, %arg1] : tensor<?x?x?xf32>
  return
}
"#,
            custom: r#"module {
  func.func @extract(%arg0: tensor<?x?x?xf32>, %arg1: index) {
    %extracted = tensor.extract %arg0[%arg1, %arg1, %arg1] : tensor<?x?x?xf32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<?x?x?xf32>, index) -> (), sym_name = "extract"}> ({
  ^bb0(%arg0: tensor<?x?x?xf32>, %arg1: index):
    %0 = "tensor.extract"(%arg0, %arg1, %arg1, %arg1) : (tensor<?x?x?xf32>, index, index, index) -> f32
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept extract_accept_1 {
            input: r#"func.func @tensor.extract(%arg0: tensor<?xf32>, %arg1: index) -> f32 {
  %0 = tensor.extract %arg0[%arg1] : tensor<?xf32>
  return %0 : f32
}
"#,
            custom: r#"module {
  func.func @tensor.extract(%arg0: tensor<?xf32>, %arg1: index) -> f32 {
    %extracted = tensor.extract %arg0[%arg1] : tensor<?xf32>
    return %extracted : f32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<?xf32>, index) -> f32, sym_name = "tensor.extract"}> ({
  ^bb0(%arg0: tensor<?xf32>, %arg1: index):
    %0 = "tensor.extract"(%arg0, %arg1) : (tensor<?xf32>, index) -> f32
    "func.return"(%0) : (f32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept extract_accept_2 {
            input: r#"func.func @propagate_index_cast(%arg0: tensor<1xi32>) -> index {
  %c0 = arith.constant 0 : index
  %0 = arith.index_cast %arg0 : tensor<1xi32> to tensor<1xindex>
  %1 = tensor.extract %0[%c0] : tensor<1xindex>
  return %1 : index
}
"#,
            custom: r#"module {
  func.func @propagate_index_cast(%arg0: tensor<1xi32>) -> index {
    %c0 = arith.constant 0 : index
    %0 = arith.index_cast %arg0 : tensor<1xi32> to tensor<1xindex>
    %extracted = tensor.extract %0[%c0] : tensor<1xindex>
    return %extracted : index
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<1xi32>) -> index, sym_name = "propagate_index_cast"}> ({
  ^bb0(%arg0: tensor<1xi32>):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "arith.index_cast"(%arg0) : (tensor<1xi32>) -> tensor<1xindex>
    %2 = "tensor.extract"(%1, %0) : (tensor<1xindex>, index) -> index
    "func.return"(%2) : (index) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept extract_cover_0 {
            input: r#"func.func @extract_from_tensor.from_elements_0d(%element : index) -> index {
  %c0 = arith.constant 0 : index
  %tensor = tensor.from_elements %element : tensor<index>
  %extracted_element = tensor.extract %tensor[] : tensor<index>
  return %extracted_element : index
}
"#,
            custom: r#"module {
  func.func @extract_from_tensor.from_elements_0d(%arg0: index) -> index {
    %c0 = arith.constant 0 : index
    %from_elements = tensor.from_elements %arg0 : tensor<index>
    %extracted = tensor.extract %from_elements[] : tensor<index>
    return %extracted : index
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (index) -> index, sym_name = "extract_from_tensor.from_elements_0d"}> ({
  ^bb0(%arg0: index):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "tensor.from_elements"(%arg0) : (index) -> tensor<index>
    %2 = "tensor.extract"(%1) : (tensor<index>) -> index
    "func.return"(%2) : (index) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
