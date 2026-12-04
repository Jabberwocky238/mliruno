#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `gpu.create_coo_aos`: Create sparse matrix in COO format operation (AoS)
///
/// The `gpu.create_coo_aos` operation initializes a sparse matrix in COO format
/// with the given sizes from the given index and values buffers. The buffers
/// must already be copied from the host to the device prior to using this
/// operation. The operation returns a handle to the sparse matrix descriptor.
/// Unlike the default `gpu.create_coo` operation, this operation builds the
/// COO format from a single index buffer in AoS format (note that this
/// feature has been deprecated in cuSparse 11.2).
///
/// If the `async` keyword is present, the op is executed asynchronously (i.e.
/// it does not block until the execution has finished on the device). In
/// that case, it returns a !gpu.async.token in addition to the environment.
///
/// Example:
///
/// ```mlir
/// %spmat, %token = gpu.create_coo_aos async [%dep] %rows, %cols, %nnz, %idxs,
///     %values : memref<?xindex>, memref<?xf64>
/// ```
#[mlir::op("gpu.create_coo_aos", format = "custom<AsyncDependencies>(type($asyncToken), $asyncDependencies) $rows `,` $cols `,` $nnz `,` $idxs `,` $values attr-dict `:` type($idxs) `,` type($values)", results(spmat, async_token))]
pub struct CreateCooAoSOp<'a> {
    #[slot(async_dependencies_ty, name = "asyncDependencies")]
    pub async_dependencies: Vec<ValueId>,
    #[slot(rows_ty)]
    pub rows: ValueId,
    #[slot(cols_ty)]
    pub cols: ValueId,
    #[slot(nnz_ty)]
    pub nnz: ValueId,
    #[slot(idxs_ty)]
    pub idxs: ValueId,
    #[slot(values_ty)]
    pub values: ValueId,
    #[dtype(is = "!gpu.async.token")]
    pub async_dependencies_ty: Type<'a>,
    #[dtype(is = index)]
    pub rows_ty: Type<'a>,
    #[dtype(is = index)]
    pub cols_ty: Type<'a>,
    #[dtype(is = index)]
    pub nnz_ty: Type<'a>,
    pub idxs_ty: Type<'a>,
    pub values_ty: Type<'a>,
    #[dtype(is = "!gpu.sparse.spmat_handle")]
    pub spmat: Type<'a>,
    #[dtype(name = "asyncToken", is = "!gpu.async.token")]
    pub async_token: Vec<Type<'a>>,
}
