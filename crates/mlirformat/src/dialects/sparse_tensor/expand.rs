#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `sparse_tensor.expand`: Expands an access pattern for insertion
///
/// Performs an access pattern expansion for the innermost levels of the
/// given tensor. This operation is useful to implement kernels in which a
/// sparse tensor appears as output. This technique is known under several
/// different names and using several alternative implementations,
/// for example, phase counter [Gustavson72], expanded or switch array
/// [Pissanetzky84], in phase scan [Duff90], access pattern expansion [Bik96],
/// and workspaces [Kjolstad19].
///
/// The `values` and `filled` arrays must have lengths equal to the
/// level-size of the innermost level (i.e., as if the innermost level
/// were *dense*).  The `added` array and `count` are used to store new
/// level-coordinates when a false value is encountered in the `filled`
/// array.  All arrays should be allocated before the loop (possibly even
/// shared between loops in a future optimization) so that their *dense*
/// initialization can be amortized over many iterations.  Setting and
/// resetting the dense arrays in the loop nest itself is kept *sparse*
/// by only iterating over set elements through an indirection using
/// the added array, so that the operations are kept proportional to
/// the number of nonzeros.
///
/// Note that this operation is "impure" in the sense that even though the
/// results are modeled through SSA values, the operation relies on a proper
/// side-effecting context that sets and resets the expanded arrays.
///
/// Example:
///
/// ```mlir
/// %values, %filled, %added, %count = sparse_tensor.expand %tensor
///   : tensor<4x4xf64, #CSR> to memref<?xf64>, memref<?xi1>, memref<?xindex>
/// ```
#[mlir::op(
    "sparse_tensor.expand",
    format = "$tensor attr-dict `:` type($tensor) `to` type($values) `,` type($filled) `,` type($added)",
    results(
        values,
        filled,
        added,
        count
    ),
    kinds(
        operands = [K::Tensor],
        results = [
            K::Any,
            K::MemRef,
            K::MemRef,
            K::Index
        ]
    ),
    types(
        "tensor" = Tp::And(&[
            Tp::RankedTensor,
            Tp::Elem(&Tp::Not(&Tp::Token))
        ]),
        "values" = Tp::And(&[
            Tp::MemRef,
            Tp::Elem(&Tp::Not(&Tp::Token)),
            Tp::HasRank,
            Tp::Rank(
                Cmp::Eq,
                1
            )
        ]),
        "filled" = Tp::And(&[
            Tp::MemRef,
            Tp::Elem(&Tp::Int(
                Some(1),
                Some(Sign::Signless)
            )),
            Tp::HasRank,
            Tp::Rank(
                Cmp::Eq,
                1
            )
        ]),
        "added" = Tp::And(&[
            Tp::MemRef,
            Tp::Elem(&Tp::Index),
            Tp::HasRank,
            Tp::Rank(
                Cmp::Eq,
                1
            )
        ]),
        "count" = Tp::Index
    )
)]
pub struct ExpandOp<'a> {
    #[slot(tensor_ty)]
    pub tensor: ValueId,
    pub tensor_ty: Type<'a>,
    pub values: Type<'a>,
    pub filled: Type<'a>,
    pub added: Type<'a>,
    #[dtype(is = index)]
    pub count: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept expand_accept_0 {
            input: r#"#SparseMatrix = #sparse_tensor.encoding<{map = (d0, d1) -> (d0 : compressed, d1 : compressed)}>

func.func @sparse_expansion(%tensor: tensor<8x8xf64, #SparseMatrix>) -> index {
  %values, %filled, %added, %count = sparse_tensor.expand %tensor
    : tensor<8x8xf64, #SparseMatrix> to memref<?xf64>, memref<?xi1>, memref<?xindex>
  return %count : index
}
"#,
            custom: r#"#sparse = #sparse_tensor.encoding<{ map = (d0, d1) -> (d0 : compressed, d1 : compressed) }>
module {
  func.func @sparse_expansion(%arg0: tensor<8x8xf64, #sparse>) -> index {
    %values, %filled, %added, %count = sparse_tensor.expand %arg0 : tensor<8x8xf64, #sparse> to memref<?xf64>, memref<?xi1>, memref<?xindex>
    return %count : index
  }
}

"#,
            generic: r#"#sparse = #sparse_tensor.encoding<{ map = (d0, d1) -> (d0 : compressed, d1 : compressed) }>
"builtin.module"() ({
  "func.func"() <{function_type = (tensor<8x8xf64, #sparse>) -> index, sym_name = "sparse_expansion"}> ({
  ^bb0(%arg0: tensor<8x8xf64, #sparse>):
    %0:4 = "sparse_tensor.expand"(%arg0) : (tensor<8x8xf64, #sparse>) -> (memref<?xf64>, memref<?xi1>, memref<?xindex>, index)
    "func.return"(%0#3) : (index) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept expand_accept_1 {
            input: r#"#sparse = #sparse_tensor.encoding<{ map = (d0, d1) -> (d0 : compressed, d1 : compressed) }>


module {
  func.func @sparse_expansion(%arg0: tensor<8x8xf64, #sparse>) -> index {
    %values, %filled, %added, %count = sparse_tensor.expand %arg0
      : tensor<8x8xf64, #sparse> to memref<?xf64>, memref<?xi1>, memref<?xindex>
    return %count : index
  }
}
"#,
            custom: r#"#sparse = #sparse_tensor.encoding<{ map = (d0, d1) -> (d0 : compressed, d1 : compressed) }>
module {
  func.func @sparse_expansion(%arg0: tensor<8x8xf64, #sparse>) -> index {
    %values, %filled, %added, %count = sparse_tensor.expand %arg0 : tensor<8x8xf64, #sparse> to memref<?xf64>, memref<?xi1>, memref<?xindex>
    return %count : index
  }
}

"#,
            generic: r#"#sparse = #sparse_tensor.encoding<{ map = (d0, d1) -> (d0 : compressed, d1 : compressed) }>
"builtin.module"() ({
  "func.func"() <{function_type = (tensor<8x8xf64, #sparse>) -> index, sym_name = "sparse_expansion"}> ({
  ^bb0(%arg0: tensor<8x8xf64, #sparse>):
    %0:4 = "sparse_tensor.expand"(%arg0) : (tensor<8x8xf64, #sparse>) -> (memref<?xf64>, memref<?xi1>, memref<?xindex>, index)
    "func.return"(%0#3) : (index) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
