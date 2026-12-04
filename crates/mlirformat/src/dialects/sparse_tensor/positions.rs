#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `sparse_tensor.positions`: Extracts the `level`-th positions array of the `tensor`
///
/// Returns the positions array of the tensor's storage at the given
/// level.  This is similar to the `bufferization.to_buffer` operation
/// in the sense that it provides a bridge between a tensor world view
/// and a bufferized world view.  Unlike the `bufferization.to_buffer`
/// operation, however, this sparse operation actually lowers into code
/// that extracts the positions array from the sparse storage itself
/// (either by calling a support library or through direct code).
///
/// Writing into the result of this operation is undefined behavior.
///
/// Example:
///
/// ```mlir
/// %1 = sparse_tensor.positions %0 { level = 1 : index }
///    : tensor<64x64xf64, #CSR> to memref<?xindex>
/// ```
#[mlir::op(
    "sparse_tensor.positions",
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
pub struct ToPositionsOp<'a> {
    #[slot(tensor_ty)]
    pub tensor: ValueId,
    #[attr(int = "index")]
    pub level: Attribute<'a>,
    pub tensor_ty: Type<'a>,
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept positions_accept_0 {
            input: r#"#SparseVector = #sparse_tensor.encoding<{map = (d0) -> (d0 : compressed)}>

func.func @sparse_positions(%arg0: tensor<128xf64, #SparseVector>) -> memref<?xindex> {
  %0 = sparse_tensor.positions %arg0 {level = 0 : index} : tensor<128xf64, #SparseVector> to memref<?xindex>
  return %0 : memref<?xindex>
}
"#,
            custom: r#"#sparse = #sparse_tensor.encoding<{ map = (d0) -> (d0 : compressed) }>
module {
  func.func @sparse_positions(%arg0: tensor<128xf64, #sparse>) -> memref<?xindex> {
    %0 = sparse_tensor.positions %arg0 {level = 0 : index} : tensor<128xf64, #sparse> to memref<?xindex>
    return %0 : memref<?xindex>
  }
}

"#,
            generic: r#"#sparse = #sparse_tensor.encoding<{ map = (d0) -> (d0 : compressed) }>
"builtin.module"() ({
  "func.func"() <{function_type = (tensor<128xf64, #sparse>) -> memref<?xindex>, sym_name = "sparse_positions"}> ({
  ^bb0(%arg0: tensor<128xf64, #sparse>):
    %0 = "sparse_tensor.positions"(%arg0) <{level = 0 : index}> : (tensor<128xf64, #sparse>) -> memref<?xindex>
    "func.return"(%0) : (memref<?xindex>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
