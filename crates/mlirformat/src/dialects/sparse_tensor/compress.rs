#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `sparse_tensor.compress`: Compressed an access pattern for insertion
///
/// Finishes a single access pattern expansion by moving inserted elements
/// into the sparse storage scheme of the given tensor with the given
/// level-coordinates.  The arity of `lvlCoords` is one less than the
/// level-rank of the tensor, with the coordinate of the innermost
/// level defined through the `added` array.  The `values` and `filled`
/// arrays are reset in a *sparse* fashion by only iterating over set
/// elements through an indirection using the `added` array, so that
/// the operations are kept proportional to the number of nonzeros.
/// See the `sparse_tensor.expand` operation for more details.
///
/// Note that this operation is "impure" in the sense that even though
/// the result is modeled through an SSA value, the insertion is eventually
/// done "in place", and referencing the old SSA value is undefined behavior.
///
/// Example:
///
/// ```mlir
/// %result = sparse_tensor.compress %values, %filled, %added, %count into %tensor[%i]
///   : memref<?xf64>, memref<?xi1>, memref<?xindex>, tensor<4x4xf64, #CSR>
/// ```
#[mlir::op(
    "sparse_tensor.compress",
    format = "$values `,` $filled `,` $added `,` $count `into` $tensor `[` $lvlCoords `]` attr-dict `:` type($values) `,` type($filled) `,` type($added) `,` type($tensor)",
    results(result),
    kinds(results = [K::Tensor]),
    types(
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
        "count" = Tp::Index,
        "tensor" = Tp::And(&[
            Tp::RankedTensor,
            Tp::Elem(&Tp::Not(&Tp::Token))
        ]),
        "lvlCoords" = Tp::Index,
        "result" = Tp::And(&[
            Tp::RankedTensor,
            Tp::Elem(&Tp::Not(&Tp::Token))
        ])
    ),
    matches("all of {tensor, result} have same type" = Same(
        What::Type,
        &[
            "tensor",
            "result"
        ]
    ))
)]
pub struct CompressOp<'a> {
    #[slot(values_ty)]
    pub values: ValueId,
    #[slot(filled_ty)]
    pub filled: ValueId,
    #[slot(added_ty)]
    pub added: ValueId,
    #[slot(count_ty)]
    pub count: ValueId,
    #[slot(result)]
    pub tensor: ValueId,
    #[slot(lvl_coords_ty, name = "lvlCoords")]
    pub lvl_coords: Vec<ValueId>,
    pub values_ty: Type<'a>,
    pub filled_ty: Type<'a>,
    pub added_ty: Type<'a>,
    #[dtype(is = index)]
    pub count_ty: Type<'a>,
    #[dtype(is = index)]
    pub lvl_coords_ty: Type<'a>,
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept compress_accept_0 {
            input: r#"#SparseMatrix = #sparse_tensor.encoding<{map = (d0, d1) -> (d0 : compressed, d1 : compressed)}>

func.func @sparse_compression(%values: memref<?xf64>,
                              %filled: memref<?xi1>,
                              %added: memref<?xindex>,
                              %count: index,
			      %tensor: tensor<8x8xf64, #SparseMatrix>,
			      %index: index) -> tensor<8x8xf64, #SparseMatrix> {
  %0 = sparse_tensor.compress %values, %filled, %added, %count into %tensor[%index]
    : memref<?xf64>, memref<?xi1>, memref<?xindex>, tensor<8x8xf64, #SparseMatrix>
  return %0 : tensor<8x8xf64, #SparseMatrix>
}
"#,
            custom: r#"#sparse = #sparse_tensor.encoding<{ map = (d0, d1) -> (d0 : compressed, d1 : compressed) }>
module {
  func.func @sparse_compression(%arg0: memref<?xf64>, %arg1: memref<?xi1>, %arg2: memref<?xindex>, %arg3: index, %arg4: tensor<8x8xf64, #sparse>, %arg5: index) -> tensor<8x8xf64, #sparse> {
    %0 = sparse_tensor.compress %arg0, %arg1, %arg2, %arg3 into %arg4[%arg5] : memref<?xf64>, memref<?xi1>, memref<?xindex>, tensor<8x8xf64, #sparse>
    return %0 : tensor<8x8xf64, #sparse>
  }
}

"#,
            generic: r#"#sparse = #sparse_tensor.encoding<{ map = (d0, d1) -> (d0 : compressed, d1 : compressed) }>
"builtin.module"() ({
  "func.func"() <{function_type = (memref<?xf64>, memref<?xi1>, memref<?xindex>, index, tensor<8x8xf64, #sparse>, index) -> tensor<8x8xf64, #sparse>, sym_name = "sparse_compression"}> ({
  ^bb0(%arg0: memref<?xf64>, %arg1: memref<?xi1>, %arg2: memref<?xindex>, %arg3: index, %arg4: tensor<8x8xf64, #sparse>, %arg5: index):
    %0 = "sparse_tensor.compress"(%arg0, %arg1, %arg2, %arg3, %arg4, %arg5) : (memref<?xf64>, memref<?xi1>, memref<?xindex>, index, tensor<8x8xf64, #sparse>, index) -> tensor<8x8xf64, #sparse>
    "func.return"(%0) : (tensor<8x8xf64, #sparse>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify compress_cover_0 {
            input: r#"#sparse = #sparse_tensor.encoding<{ map = (d0, d1) -> (d0 : compressed, d1 : compressed) }>
"builtin.module"() ({
  "func.func"() <{function_type = (memref<?xf64>, memref<?xi1>, memref<?xindex>, index, tensor<8x8xf64, #sparse>, index) -> tensor<8x8xf64, #sparse>, sym_name = "sparse_compression"}> ({
  ^bb0(%arg0: memref<?xf64>, %arg1: memref<?xi1>, %arg2: memref<?xindex>, %arg3: index, %arg4: tensor<8x8xf64, #sparse>, %arg5: index):
    %0 = "sparse_tensor.compress"(%arg0, %arg1, %arg2, %arg3, %arg4) : (memref<?xf64>, memref<?xi1>, memref<?xindex>, index, tensor<8x8xf64, #sparse>) -> tensor<8x8xf64, #sparse>
    "func.return"(%0) : (tensor<8x8xf64, #sparse>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'sparse_tensor.compress' op incorrect number of coordinates"#,
        }
    }
}
