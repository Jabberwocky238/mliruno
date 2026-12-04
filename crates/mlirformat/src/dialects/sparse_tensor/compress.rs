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
#[mlir::op("sparse_tensor.compress", format = "$values `,` $filled `,` $added `,` $count `into` $tensor `[` $lvlCoords `]` attr-dict `:` type($values) `,` type($filled) `,` type($added) `,` type($tensor)", results(result), kinds(results = [K::Tensor]))]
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
