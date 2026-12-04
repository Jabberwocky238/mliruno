#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `sparse_tensor.load`: Rematerializes tensor from underlying sparse storage format
///
/// Rematerializes a tensor from the underlying sparse storage format of the
/// given tensor. This is similar to the `bufferization.to_tensor` operation
/// in the sense that it provides a bridge between a bufferized world view
/// and a tensor world view. Unlike the `bufferization.to_tensor` operation,
/// however, this sparse operation is used only temporarily to maintain a
/// correctly typed intermediate representation during progressive
/// bufferization.
///
/// The `hasInserts` attribute denote whether insertions to the underlying
/// sparse storage format may have occurred, in which case the underlying
/// sparse storage format needs to be finalized. Otherwise, the operation
/// simply folds away.
///
/// Note that this operation is "impure" in the sense that even though
/// the result is modeled through an SSA value, the operation relies on
/// a proper context of materializing and inserting the tensor value.
///
/// Examples:
///
/// ```mlir
/// %result = sparse_tensor.load %tensor : tensor<8xf64, #SV>
///
/// %1 = sparse_tensor.load %0 hasInserts : tensor<16x32xf32, #CSR>
/// ```
#[mlir::op(
    "sparse_tensor.load",
    format = "$tensor (`hasInserts` $hasInserts^)? attr-dict `:` type($tensor)",
    results(result),
    traits(SameOperandsAndResultType),
    ods("hasInserts" = C::Unit),
    kinds(
        operands = [K::Tensor],
        results = [K::Tensor]
    ),
    types(
        "tensor" = Tp::And(&[
            Tp::RankedTensor,
            Tp::Elem(&Tp::Not(&Tp::Token))
        ]),
        "result" = Tp::And(&[
            Tp::Tensor,
            Tp::Elem(&Tp::Not(&Tp::Token))
        ])
    )
)]
pub struct LoadOp<'a> {
    #[slot(result)]
    pub tensor: ValueId,
    #[attr(name = "hasInserts")]
    pub has_inserts: bool,
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept load_accept_0 {
            input: r#"#SV = #sparse_tensor.encoding<{ map = (d0) -> (d0 : compressed) }>

func.func @empty_sparse_vector(%arg0: index) -> tensor<?xf64, #SV> {
  %0 = tensor.empty(%arg0) : tensor<?xf64, #SV>
  %1 = sparse_tensor.load %0 : tensor<?xf64, #SV>
  return %1 : tensor<?xf64, #SV>
}
"#,
            custom: r#"#sparse = #sparse_tensor.encoding<{ map = (d0) -> (d0 : compressed) }>
module {
  func.func @empty_sparse_vector(%arg0: index) -> tensor<?xf64, #sparse> {
    %0 = tensor.empty(%arg0) : tensor<?xf64, #sparse>
    %1 = sparse_tensor.load %0 : tensor<?xf64, #sparse>
    return %1 : tensor<?xf64, #sparse>
  }
}

"#,
            generic: r#"#sparse = #sparse_tensor.encoding<{ map = (d0) -> (d0 : compressed) }>
"builtin.module"() ({
  "func.func"() <{function_type = (index) -> tensor<?xf64, #sparse>, sym_name = "empty_sparse_vector"}> ({
  ^bb0(%arg0: index):
    %0 = "tensor.empty"(%arg0) : (index) -> tensor<?xf64, #sparse>
    %1 = "sparse_tensor.load"(%0) : (tensor<?xf64, #sparse>) -> tensor<?xf64, #sparse>
    "func.return"(%1) : (tensor<?xf64, #sparse>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept load_accept_1 {
            input: r#"#DenseMatrix = #sparse_tensor.encoding<{map = (d0, d1) -> (d0 : dense, d1 : dense)}>

func.func @sparse_load(%arg0: tensor<16x32xf64, #DenseMatrix>) -> tensor<16x32xf64, #DenseMatrix> {
  %0 = sparse_tensor.load %arg0 : tensor<16x32xf64, #DenseMatrix>
  return %0 : tensor<16x32xf64, #DenseMatrix>
}
"#,
            custom: r#"#sparse = #sparse_tensor.encoding<{ map = (d0, d1) -> (d0 : dense, d1 : dense) }>
module {
  func.func @sparse_load(%arg0: tensor<16x32xf64, #sparse>) -> tensor<16x32xf64, #sparse> {
    %0 = sparse_tensor.load %arg0 : tensor<16x32xf64, #sparse>
    return %0 : tensor<16x32xf64, #sparse>
  }
}

"#,
            generic: r#"#sparse = #sparse_tensor.encoding<{ map = (d0, d1) -> (d0 : dense, d1 : dense) }>
"builtin.module"() ({
  "func.func"() <{function_type = (tensor<16x32xf64, #sparse>) -> tensor<16x32xf64, #sparse>, sym_name = "sparse_load"}> ({
  ^bb0(%arg0: tensor<16x32xf64, #sparse>):
    %0 = "sparse_tensor.load"(%arg0) : (tensor<16x32xf64, #sparse>) -> tensor<16x32xf64, #sparse>
    "func.return"(%0) : (tensor<16x32xf64, #sparse>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept load_accept_2 {
            input: r#"#DenseMatrix = #sparse_tensor.encoding<{map = (d0, d1) -> (d0 : dense, d1 : dense)}>

func.func @sparse_load_ins(%arg0: tensor<16x32xf64, #DenseMatrix>) -> tensor<16x32xf64, #DenseMatrix> {
  %0 = sparse_tensor.load %arg0 hasInserts : tensor<16x32xf64, #DenseMatrix>
  return %0 : tensor<16x32xf64, #DenseMatrix>
}
"#,
            custom: r#"#sparse = #sparse_tensor.encoding<{ map = (d0, d1) -> (d0 : dense, d1 : dense) }>
module {
  func.func @sparse_load_ins(%arg0: tensor<16x32xf64, #sparse>) -> tensor<16x32xf64, #sparse> {
    %0 = sparse_tensor.load %arg0 hasInserts : tensor<16x32xf64, #sparse>
    return %0 : tensor<16x32xf64, #sparse>
  }
}

"#,
            generic: r#"#sparse = #sparse_tensor.encoding<{ map = (d0, d1) -> (d0 : dense, d1 : dense) }>
"builtin.module"() ({
  "func.func"() <{function_type = (tensor<16x32xf64, #sparse>) -> tensor<16x32xf64, #sparse>, sym_name = "sparse_load_ins"}> ({
  ^bb0(%arg0: tensor<16x32xf64, #sparse>):
    %0 = "sparse_tensor.load"(%arg0) <{hasInserts}> : (tensor<16x32xf64, #sparse>) -> tensor<16x32xf64, #sparse>
    "func.return"(%0) : (tensor<16x32xf64, #sparse>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
