#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `tensor.rank`: rank operation
///
/// The `tensor.rank` operation takes a tensor operand and returns its rank.
///
/// Example:
///
/// ```mlir
/// %0 = tensor.rank %arg0 : tensor<*xf32>
/// %1 = tensor.rank %arg1 : tensor<?x?xf32>
/// ```
#[mlir::op(
    "tensor.rank",
    asm_name = "rank",
    format = "$tensor attr-dict `:` type($tensor)",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    kinds(
        operands = [K::Tensor],
        results = [K::Index]
    ),
    types("tensor" = Tp::And(&[
        Tp::Tensor,
        Tp::Elem(&Tp::Not(&Tp::Token))
    ]))
)]
pub struct RankOp<'a> {
    #[slot(tensor_ty)]
    pub tensor: ValueId,
    pub tensor_ty: Type<'a>,
    #[dtype(is = index)]
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept rank_accept_0 {
            input: r#"func.func @rank(%arg0: tensor<*xf32>) -> index {
  %0 = tensor.rank %arg0 : tensor<*xf32>
  return %0 : index
}
"#,
            custom: r#"module {
  func.func @rank(%arg0: tensor<*xf32>) -> index {
    %rank = tensor.rank %arg0 : tensor<*xf32>
    return %rank : index
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<*xf32>) -> index, sym_name = "rank"}> ({
  ^bb0(%arg0: tensor<*xf32>):
    %0 = "tensor.rank"(%arg0) : (tensor<*xf32>) -> index
    "func.return"(%0) : (index) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept rank_accept_1 {
            input: r#"func.func @rank(%t : tensor<4x4x?xf32>) {
  %0 = "tensor.rank"(%t) : (tensor<4x4x?xf32>) -> index

  %1 = tensor.rank %t : tensor<4x4x?xf32>
  return
}
"#,
            custom: r#"module {
  func.func @rank(%arg0: tensor<4x4x?xf32>) {
    %rank = tensor.rank %arg0 : tensor<4x4x?xf32>
    %rank_0 = tensor.rank %arg0 : tensor<4x4x?xf32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<4x4x?xf32>) -> (), sym_name = "rank"}> ({
  ^bb0(%arg0: tensor<4x4x?xf32>):
    %0 = "tensor.rank"(%arg0) : (tensor<4x4x?xf32>) -> index
    %1 = "tensor.rank"(%arg0) : (tensor<4x4x?xf32>) -> index
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept rank_accept_2 {
            input: r#"func.func @fold_rank() -> (index) {
  %const_0 = arith.constant dense<[[[1, -2, 1, 36]], [[0, 2, -1, 64]]]>
    : tensor<2x1x4xi32>

  %rank_0 = tensor.rank %const_0 : tensor<2x1x4xi32>

  return %rank_0 : index
}
"#,
            custom: r#"module {
  func.func @fold_rank() -> index {
    %cst = arith.constant dense<[[[1, -2, 1, 36]], [[0, 2, -1, 64]]]> : tensor<2x1x4xi32>
    %rank = tensor.rank %cst : tensor<2x1x4xi32>
    return %rank : index
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> index, sym_name = "fold_rank"}> ({
    %0 = "arith.constant"() <{value = dense<[[[1, -2, 1, 36]], [[0, 2, -1, 64]]]> : tensor<2x1x4xi32>}> : () -> tensor<2x1x4xi32>
    %1 = "tensor.rank"(%0) : (tensor<2x1x4xi32>) -> index
    "func.return"(%1) : (index) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
