#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `sparse_tensor.sort`: Sorts the arrays in xs and ys lexicographically on the integral values found in the xs list
///
/// Sorts the `xs` values along with some `ys` values that are put in a single linear
/// buffer `xy`.  The affine map attribute `perm_map` specifies the permutation to be
/// applied on the `xs` before comparison, the rank of the permutation map
/// also specifies the number of `xs` values in `xy`.
/// The optional index attribute `ny` provides the number of `ys` values in `xy`.
/// When `ny` is not explicitly specified, its value is 0.
/// This instruction supports a more efficient way to store the COO definition
/// in sparse tensor type.
///
/// The buffer xy should have a dimension not less than n * (rank(perm_map) + ny) while the
/// buffers in `ys` should have a dimension not less than `n`. The behavior of
/// the operator is undefined if this condition is not met.
///
/// Example:
///
/// ```mlir
/// sparse_tensor.sort insertion_sort_stable %n, %x { perm_map = affine_map<(i,j) -> (j,i)> }
///   : memref<?xindex>
/// ```
#[mlir::op(
    "sparse_tensor.sort",
    format = "$algorithm $n`,`$xy (`jointly` $ys^)? attr-dict`:` type($xy) (`jointly` type($ys)^)?",
    ods(
        "ny" = C::Index,
        "algorithm" = C::DialectCases(
            "sparse_tensor.SparseTensorSortAlgorithm",
            Pick::OneOf(&[
                "hybrid_quick_sort",
                "insertion_sort_stable",
                "quick_sort",
                "heap_sort"
            ])
        )
    ),
    types(
        "n" = Tp::Index,
        "xy" = Tp::And(&[
            Tp::MemRef,
            Tp::Elem(&Tp::Or(&[
                Tp::Int(
                    None,
                    None
                ),
                Tp::Index
            ])),
            Tp::HasRank,
            Tp::Rank(
                Cmp::Eq,
                1
            )
        ]),
        "ys" = Tp::And(&[
            Tp::MemRef,
            Tp::Elem(&Tp::Not(&Tp::Token)),
            Tp::HasRank,
            Tp::Rank(
                Cmp::Eq,
                1
            )
        ])
    )
)]
pub struct SortOp<'a> {
    #[slot(n_ty)]
    pub n: ValueId,
    #[slot(xy_ty)]
    pub xy: ValueId,
    #[slot(ys_ty)]
    pub ys: Vec<ValueId>,
    pub perm_map: Attribute<'a>,
    #[attr(int = "index")]
    pub ny: Option<Attribute<'a>>,
    #[attr(dialect = "sparse_tensor<SparseTensorSortAlgorithm")]
    pub algorithm: Attribute<'a>,
    #[dtype(is = index)]
    pub n_ty: Type<'a>,
    pub xy_ty: Type<'a>,
    pub ys_ty: Vec<Type<'a>>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept sort_accept_0 {
            input: r#"#ID_MAP = affine_map<(i,j) -> (i,j)>

func.func @sparse_sort_coo(%arg0: index, %arg1: memref<?xindex>) -> (memref<?xindex>) {
  sparse_tensor.sort hybrid_quick_sort %arg0, %arg1 {perm_map = #ID_MAP, ny = 1 : index}: memref<?xindex>
  return %arg1 : memref<?xindex>
}
"#,
            custom: r#"#map = affine_map<(d0, d1) -> (d0, d1)>
module {
  func.func @sparse_sort_coo(%arg0: index, %arg1: memref<?xindex>) -> memref<?xindex> {
    sparse_tensor.sort hybrid_quick_sort %arg0, %arg1 {ny = 1 : index, perm_map = #map} : memref<?xindex>
    return %arg1 : memref<?xindex>
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1) -> (d0, d1)>
"builtin.module"() ({
  "func.func"() <{function_type = (index, memref<?xindex>) -> memref<?xindex>, sym_name = "sparse_sort_coo"}> ({
  ^bb0(%arg0: index, %arg1: memref<?xindex>):
    "sparse_tensor.sort"(%arg0, %arg1) <{algorithm = #sparse_tensor<SparseTensorSortAlgorithm hybrid_quick_sort>, ny = 1 : index, perm_map = #map}> : (index, memref<?xindex>) -> ()
    "func.return"(%arg1) : (memref<?xindex>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept sort_accept_1 {
            input: r#"#ID_MAP = affine_map<(i,j) -> (i,j)>

func.func @sparse_sort_coo_stable(%arg0: index, %arg1: memref<?xi64>, %arg2: memref<?xf32>) -> (memref<?xi64>, memref<?xf32>) {
  sparse_tensor.sort insertion_sort_stable %arg0, %arg1 jointly %arg2 {perm_map = #ID_MAP, ny = 1 : index}: memref<?xi64> jointly memref<?xf32>
  return %arg1, %arg2 : memref<?xi64>, memref<?xf32>
}
"#,
            custom: r#"#map = affine_map<(d0, d1) -> (d0, d1)>
module {
  func.func @sparse_sort_coo_stable(%arg0: index, %arg1: memref<?xi64>, %arg2: memref<?xf32>) -> (memref<?xi64>, memref<?xf32>) {
    sparse_tensor.sort insertion_sort_stable %arg0, %arg1 jointly %arg2 {ny = 1 : index, perm_map = #map} : memref<?xi64> jointly memref<?xf32>
    return %arg1, %arg2 : memref<?xi64>, memref<?xf32>
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1) -> (d0, d1)>
"builtin.module"() ({
  "func.func"() <{function_type = (index, memref<?xi64>, memref<?xf32>) -> (memref<?xi64>, memref<?xf32>), sym_name = "sparse_sort_coo_stable"}> ({
  ^bb0(%arg0: index, %arg1: memref<?xi64>, %arg2: memref<?xf32>):
    "sparse_tensor.sort"(%arg0, %arg1, %arg2) <{algorithm = #sparse_tensor<SparseTensorSortAlgorithm insertion_sort_stable>, ny = 1 : index, perm_map = #map}> : (index, memref<?xi64>, memref<?xf32>) -> ()
    "func.return"(%arg1, %arg2) : (memref<?xi64>, memref<?xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept sort_accept_2 {
            input: r#"#ID_MAP=affine_map<(d0, d1) -> (d0, d1)>

func.func @sparse_sort_coo_heap(%arg0: index, %arg1: memref<100xindex>, %arg2: memref<?xf32>, %arg3: memref<10xi32>) -> (memref<100xindex>, memref<?xf32>, memref<10xi32>) {
  sparse_tensor.sort heap_sort %arg0, %arg1 jointly %arg2, %arg3 {perm_map = #ID_MAP, ny = 1: index} : memref<100xindex> jointly memref<?xf32>, memref<10xi32>
  return %arg1, %arg2, %arg3 : memref<100xindex>, memref<?xf32>, memref<10xi32>
}
"#,
            custom: r#"#map = affine_map<(d0, d1) -> (d0, d1)>
module {
  func.func @sparse_sort_coo_heap(%arg0: index, %arg1: memref<100xindex>, %arg2: memref<?xf32>, %arg3: memref<10xi32>) -> (memref<100xindex>, memref<?xf32>, memref<10xi32>) {
    sparse_tensor.sort heap_sort %arg0, %arg1 jointly %arg2, %arg3 {ny = 1 : index, perm_map = #map} : memref<100xindex> jointly memref<?xf32>, memref<10xi32>
    return %arg1, %arg2, %arg3 : memref<100xindex>, memref<?xf32>, memref<10xi32>
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1) -> (d0, d1)>
"builtin.module"() ({
  "func.func"() <{function_type = (index, memref<100xindex>, memref<?xf32>, memref<10xi32>) -> (memref<100xindex>, memref<?xf32>, memref<10xi32>), sym_name = "sparse_sort_coo_heap"}> ({
  ^bb0(%arg0: index, %arg1: memref<100xindex>, %arg2: memref<?xf32>, %arg3: memref<10xi32>):
    "sparse_tensor.sort"(%arg0, %arg1, %arg2, %arg3) <{algorithm = #sparse_tensor<SparseTensorSortAlgorithm heap_sort>, ny = 1 : index, perm_map = #map}> : (index, memref<100xindex>, memref<?xf32>, memref<10xi32>) -> ()
    "func.return"(%arg1, %arg2, %arg3) : (memref<100xindex>, memref<?xf32>, memref<10xi32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept sort_cover_0 {
            input: r#"#map = affine_map<(d0, d1) -> (d0, d1)>
"builtin.module"() ({
  "func.func"() <{function_type = (index, memref<?xindex>) -> memref<?xindex>, sym_name = "sparse_sort_coo"}> ({
  ^bb0(%arg0: index, %arg1: memref<?xindex>):
    "sparse_tensor.sort"(%arg0, %arg1) <{algorithm = #sparse_tensor<SparseTensorSortAlgorithm hybrid_quick_sort>, perm_map = #map}> : (index, memref<?xindex>) -> ()
    "func.return"(%arg1) : (memref<?xindex>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"#map = affine_map<(d0, d1) -> (d0, d1)>
module {
  func.func @sparse_sort_coo(%arg0: index, %arg1: memref<?xindex>) -> memref<?xindex> {
    sparse_tensor.sort hybrid_quick_sort %arg0, %arg1 {perm_map = #map} : memref<?xindex>
    return %arg1 : memref<?xindex>
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1) -> (d0, d1)>
"builtin.module"() ({
  "func.func"() <{function_type = (index, memref<?xindex>) -> memref<?xindex>, sym_name = "sparse_sort_coo"}> ({
  ^bb0(%arg0: index, %arg1: memref<?xindex>):
    "sparse_tensor.sort"(%arg0, %arg1) <{algorithm = #sparse_tensor<SparseTensorSortAlgorithm hybrid_quick_sort>, perm_map = #map}> : (index, memref<?xindex>) -> ()
    "func.return"(%arg1) : (memref<?xindex>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
