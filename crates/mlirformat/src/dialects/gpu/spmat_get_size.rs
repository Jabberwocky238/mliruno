#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `gpu.spmat_get_size`: SpMat get size operation
///
/// The `gpu.spmat_get_size` operation retrieves the number of rows, number of
/// columns, and number of non-zero elements of a sparse matrix.
///
/// If the `async` keyword is present, the op is executed asynchronously (i.e.
/// it does not block until the execution has finished on the device). In
/// that case, it returns a `!gpu.async.token` in addition to the environment.
///
/// Example:
///
/// ```mlir
/// %rows, %cols, %nnz, %token = gpu.spmat_get_size async [%dep] %spmatC
/// ```
#[mlir::op("gpu.spmat_get_size", format = "custom<AsyncDependencies>(type($asyncToken), $asyncDependencies) $spmat attr-dict", results(rows, cols, nnz, async_token))]
pub struct SpMatGetSizeOp<'a> {
    #[slot(async_dependencies_ty, name = "asyncDependencies")]
    pub async_dependencies: Vec<ValueId>,
    #[slot(spmat_ty)]
    pub spmat: ValueId,
    #[dtype(is = "!gpu.async.token")]
    pub async_dependencies_ty: Type<'a>,
    #[dtype(is = "!gpu.sparse.spmat_handle")]
    pub spmat_ty: Type<'a>,
    #[dtype(is = index)]
    pub rows: Type<'a>,
    #[dtype(is = index)]
    pub cols: Type<'a>,
    #[dtype(is = index)]
    pub nnz: Type<'a>,
    #[dtype(name = "asyncToken", is = "!gpu.async.token")]
    pub async_token: Vec<Type<'a>>,
}
