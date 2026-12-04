#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `sparse_tensor.values`: Extracts numerical values array from a tensor
///
/// Returns the values array of the sparse storage format for the given
/// sparse tensor, independent of the actual dimension. This is similar to
/// the `bufferization.to_buffer` operation in the sense that it provides a bridge
/// between a tensor world view and a bufferized world view. Unlike the
/// `bufferization.to_buffer` operation, however, this sparse operation actually
/// lowers into code that extracts the values array from the sparse storage
/// scheme (either by calling a support library or through direct code).
///
/// Writing into the result of this operation is undefined behavior.
///
/// Example:
///
/// ```mlir
/// %1 = sparse_tensor.values %0 : tensor<64x64xf64, #CSR> to memref<?xf64>
/// ```
#[mlir::op(
    "sparse_tensor.values",
    format = "$tensor attr-dict `:` type($tensor) `to` type($result)",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    kinds(
        operands = [K::Tensor],
        results = [K::MemRef]
    ),
    types(
        "tensor" = Tp::And(&[
            Tp::RankedTensor,
            Tp::Elem(&Tp::Not(&Tp::Token))
        ]),
        "result" = Tp::And(&[
            Tp::MemRef,
            Tp::Elem(&Tp::Not(&Tp::Token)),
            Tp::HasRank,
            Tp::Rank(
                Cmp::Ge,
                1
            )
        ])
    )
)]
pub struct ToValuesOp<'a> {
    #[slot(tensor_ty)]
    pub tensor: ValueId,
    pub tensor_ty: Type<'a>,
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept values_accept_0 {
            input: r#"#SparseVector = #sparse_tensor.encoding<{map = (d0) -> (d0 : compressed)}>

func.func @sparse_values(%arg0: tensor<128xf64, #SparseVector>) -> memref<?xf64> {
  %0 = sparse_tensor.values %arg0 : tensor<128xf64, #SparseVector> to memref<?xf64>
  return %0 : memref<?xf64>
}
"#,
            custom: r#"#sparse = #sparse_tensor.encoding<{ map = (d0) -> (d0 : compressed) }>
module {
  func.func @sparse_values(%arg0: tensor<128xf64, #sparse>) -> memref<?xf64> {
    %0 = sparse_tensor.values %arg0 : tensor<128xf64, #sparse> to memref<?xf64>
    return %0 : memref<?xf64>
  }
}

"#,
            generic: r#"#sparse = #sparse_tensor.encoding<{ map = (d0) -> (d0 : compressed) }>
"builtin.module"() ({
  "func.func"() <{function_type = (tensor<128xf64, #sparse>) -> memref<?xf64>, sym_name = "sparse_values"}> ({
  ^bb0(%arg0: tensor<128xf64, #sparse>):
    %0 = "sparse_tensor.values"(%arg0) : (tensor<128xf64, #sparse>) -> memref<?xf64>
    "func.return"(%0) : (memref<?xf64>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
