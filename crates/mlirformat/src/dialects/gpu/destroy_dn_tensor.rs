#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `gpu.destroy_dn_tensor`: Destroy dense tensor operation
///
/// The `gpu.destroy_dn_tensor` operation releases all resources of a dense
/// tensor represented by a handle that was previously created by a
/// `gpu.create_dn_tensor` operation.
///
/// If the `async` keyword is present, the op is executed asynchronously (i.e.
/// it does not block until the execution has finished on the device). In
/// that case, it returns a !gpu.async.token in addition to the environment.
///
/// Example:
///
/// ```mlir
/// %token = gpu.destroy_dn_tensor async [%dep] %dnTensor
/// ```
#[mlir::op("gpu.destroy_dn_tensor", format = "custom<AsyncDependencies>(type($asyncToken), $asyncDependencies) $dnTensor attr-dict", results(async_token))]
pub struct DestroyDnTensorOp<'a> {
    #[slot(async_dependencies_ty, name = "asyncDependencies")]
    pub async_dependencies: Vec<ValueId>,
    #[slot(dn_tensor_ty, name = "dnTensor")]
    pub dn_tensor: ValueId,
    #[dtype(is = "!gpu.async.token")]
    pub async_dependencies_ty: Type<'a>,
    #[dtype(is = "!gpu.sparse.dntensor_handle")]
    pub dn_tensor_ty: Type<'a>,
    #[dtype(name = "asyncToken", is = "!gpu.async.token")]
    pub async_token: Vec<Type<'a>>,
}
