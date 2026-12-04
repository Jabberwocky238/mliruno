#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `gpu.spgemm_destroy_descr`: SpGEMM Destroy Descr operation
///
/// The `gpu.spgemm_destroy_descr` destroys the SpGEMM operation descriptor.
///
/// If the `async` keyword is present, the op is executed asynchronously (i.e.
/// it does not block until the execution has finished on the device). In
/// that case, it returns a `!gpu.async.token` in addition to the environment.
///
/// Example:
///
/// ```mlir
/// %token = gpu.spgemm_destroy_descr async [%dep] %desc
/// ```
#[mlir::op("gpu.spgemm_destroy_descr", format = "custom<AsyncDependencies>(type($asyncToken), $asyncDependencies) $desc attr-dict", results(async_token))]
pub struct SpGEMMDestroyDescrOp<'a> {
    #[slot(async_dependencies_ty, name = "asyncDependencies")]
    pub async_dependencies: Vec<ValueId>,
    #[slot(desc_ty)]
    pub desc: ValueId,
    #[dtype(is = "!gpu.async.token")]
    pub async_dependencies_ty: Type<'a>,
    #[dtype(is = "!gpu.sparse.spgemmop_handle")]
    pub desc_ty: Type<'a>,
    #[dtype(name = "asyncToken", is = "!gpu.async.token")]
    pub async_token: Vec<Type<'a>>,
}
