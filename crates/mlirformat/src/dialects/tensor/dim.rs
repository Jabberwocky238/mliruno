#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `tensor.dim`: dimension index operation
///
/// The `tensor.dim` operation takes a tensor and a dimension operand of type
/// `index`. It returns the size of the requested dimension of the given
/// tensor. If the dimension index is out of bounds, the behavior is undefined.
///
/// The specified tensor type is that of the first operand.
///
/// Example:
///
/// ```mlir
/// // Always returns 4, can be constant folded:
/// %c0 = arith.constant 0 : index
/// %x = tensor.dim %A, %c0 : tensor<4x?xf32>
///
/// // Return the dynamic dimension of %A.
/// %c1 = arith.constant 1 : index
/// %y = tensor.dim %A, %c1 : tensor<4x?xf32>
///
/// // Equivalent generic form:
/// %x = "tensor.dim"(%A, %c0) : (tensor<4x?xf32>, index) -> index
/// %y = "tensor.dim"(%A, %c1) : (tensor<4x?xf32>, index) -> index
/// ```
#[mlir::op(
    "tensor.dim",
    asm_name = "dim",
    format = "attr-dict $source `,` $index `:` type($source)",
    results(result),
    traits(ConditionallySpeculatable),
    effects(),
    kinds(
        operands = [
            K::Tensor,
            K::Index
        ],
        results = [K::Index]
    ),
    types(
        "source" = Tp::Or(&[
            Tp::And(&[
                Tp::UnrankedTensor,
                Tp::Elem(&Tp::Not(&Tp::Token))
            ]),
            Tp::And(&[
                Tp::Tensor,
                Tp::HasRank,
                Tp::Rank(
                    Cmp::Ge,
                    1
                ),
                Tp::Elem(&Tp::Not(&Tp::Token))
            ])
        ]),
        "index" = Tp::Index,
        "result" = Tp::Index
    )
)]
pub struct DimOp<'a> {
    #[slot(source_ty)]
    pub source: ValueId,
    #[slot(index_ty)]
    pub index: ValueId,
    pub source_ty: Type<'a>,
    #[dtype(is = index)]
    pub index_ty: Type<'a>,
    #[dtype(is = index)]
    pub result: Type<'a>,
}


impl<'a> crate::ConditionallySpeculatable<'a> for DimOp<'a> {
    /// `DimOp::getSpeculatability` (TensorOps.cpp): a constant index within the rank of a ranked tensor
    fn get_speculatability<O: crate::Registry<'a>>(&self, ssa: &mlircontext::SSA<'a, O>, op: mlircontext::OpId) -> crate::Speculatability {
        crate::interfaces::dim_speculatability(ssa, DimOp::source(ssa, op), DimOp::index(ssa, op), mlircontext::ShapedKind::Tensor)
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept dim_accept_0 {
            input: r#"func.func @dim(%arg0: tensor<*xf32>, %arg1: index) -> index {
  %0 = tensor.dim %arg0, %arg1 : tensor<*xf32>
  return %0 : index
}
"#,
            custom: r#"module {
  func.func @dim(%arg0: tensor<*xf32>, %arg1: index) -> index {
    %dim = tensor.dim %arg0, %arg1 : tensor<*xf32>
    return %dim : index
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<*xf32>, index) -> index, sym_name = "dim"}> ({
  ^bb0(%arg0: tensor<*xf32>, %arg1: index):
    %0 = "tensor.dim"(%arg0, %arg1) : (tensor<*xf32>, index) -> index
    "func.return"(%0) : (index) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept dim_accept_1 {
            input: r#"func.func @dim_const(%t: tensor<3x5xi32>) -> index {
  %c0 = arith.constant 0 : index
  %0 = tensor.dim %t, %c0 : tensor<3x5xi32>
  return %0 : index
}
"#,
            custom: r#"module {
  func.func @dim_const(%arg0: tensor<3x5xi32>) -> index {
    %c0 = arith.constant 0 : index
    %dim = tensor.dim %arg0, %c0 : tensor<3x5xi32>
    return %dim : index
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<3x5xi32>) -> index, sym_name = "dim_const"}> ({
  ^bb0(%arg0: tensor<3x5xi32>):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "tensor.dim"(%arg0, %0) : (tensor<3x5xi32>, index) -> index
    "func.return"(%1) : (index) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept dim_accept_2 {
            input: r#"func.func @main() {
  %c4 = arith.constant 4 : index
  %tensor = tensor.empty() : tensor<1xf32>

  %dim = tensor.dim %tensor, %c4 : tensor<1xf32>

  return
}
"#,
            custom: r#"module {
  func.func @main() {
    %c4 = arith.constant 4 : index
    %0 = tensor.empty() : tensor<1xf32>
    %dim = tensor.dim %0, %c4 : tensor<1xf32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "main"}> ({
    %0 = "arith.constant"() <{value = 4 : index}> : () -> index
    %1 = "tensor.empty"() : () -> tensor<1xf32>
    %2 = "tensor.dim"(%1, %0) : (tensor<1xf32>, index) -> index
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
