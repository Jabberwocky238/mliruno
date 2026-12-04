#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `gpu.destroy_sp_mat`: Destroy sparse matrix operation
///
/// The `gpu.destroy_sp_mat` operation releases all resources of a sparse
/// matrix represented by a handle that was previously created by a
/// one of the sparse matrix creation operations.
///
/// If the `async` keyword is present, the op is executed asynchronously (i.e.
/// it does not block until the execution has finished on the device). In
/// that case, it returns a !gpu.async.token in addition to the environment.
///
/// Example:
///
/// ```mlir
/// %token = gpu.destroy_sp_mat async [%dep] %spmat
/// ```
#[mlir::op("gpu.destroy_sp_mat", format = "custom<AsyncDependencies>(type($asyncToken), $asyncDependencies) $spmat attr-dict", results(async_token))]
pub struct DestroySpMatOp<'a> {
    #[slot(async_dependencies_ty, name = "asyncDependencies")]
    pub async_dependencies: Vec<ValueId>,
    #[slot(spmat_ty)]
    pub spmat: ValueId,
    #[dtype(is = "!gpu.async.token")]
    pub async_dependencies_ty: Type<'a>,
    #[dtype(is = "!gpu.sparse.spmat_handle")]
    pub spmat_ty: Type<'a>,
    #[dtype(name = "asyncToken", is = "!gpu.async.token")]
    pub async_token: Vec<Type<'a>>,
}
