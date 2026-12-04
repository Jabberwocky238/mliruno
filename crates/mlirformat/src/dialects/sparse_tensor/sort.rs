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
#[mlir::op("sparse_tensor.sort", format = "$algorithm $n`,`$xy (`jointly` $ys^)? attr-dict`:` type($xy) (`jointly` type($ys)^)?", ods("ny" = C::Index, "algorithm" = C::DialectCases("sparse_tensor.SparseTensorSortAlgorithm", Pick::OneOf(&["hybrid_quick_sort", "insertion_sort_stable", "quick_sort", "heap_sort"]))))]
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
