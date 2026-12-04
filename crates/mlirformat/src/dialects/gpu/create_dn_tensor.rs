#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `gpu.create_dn_tensor`: Create dense tensor operation
///
/// The `gpu.create_dn_tensor` operation initializes a dense tensor from
/// the given values buffer and sizes. The buffer must already be copied
/// from the host to the device prior to using this operation. The
/// operation returns a handle to the dense tensor descriptor.
///
/// If the `async` keyword is present, the op is executed asynchronously (i.e.
/// it does not block until the execution has finished on the device). In
/// that case, it returns a !gpu.async.token in addition to the environment.
///
/// Example:
///
/// ```mlir
/// %dmat, %token = gpu.create_dn_tensor async [%dep] %mem, %dims : index, index into memref<?xf64>
/// ```
#[mlir::op("gpu.create_dn_tensor", format = "custom<AsyncDependencies>(type($asyncToken), $asyncDependencies) $memref `,` $dims attr-dict `:` type($dims) `into` type($memref)", results(dn_tensor, async_token), traits(AttrSizedOperandSegments))]
pub struct CreateDnTensorOp<'a> {
    #[slot(async_dependencies_ty, name = "asyncDependencies")]
    pub async_dependencies: Vec<ValueId>,
    #[slot(memref_ty)]
    pub memref: ValueId,
    #[slot(dims_ty)]
    pub dims: Vec<ValueId>,
    #[dtype(is = "!gpu.async.token")]
    pub async_dependencies_ty: Type<'a>,
    pub memref_ty: Type<'a>,
    #[dtype(is = index)]
    pub dims_ty: Type<'a>,
    #[dtype(is = "!gpu.sparse.dntensor_handle")]
    pub dn_tensor: Type<'a>,
    #[dtype(name = "asyncToken", is = "!gpu.async.token")]
    pub async_token: Vec<Type<'a>>,
}
