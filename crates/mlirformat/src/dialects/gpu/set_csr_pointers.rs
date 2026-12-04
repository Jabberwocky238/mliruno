#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `gpu.set_csr_pointers`: SpGEMM get size operation
///
/// The `gpu.set_csr_pointers` assigns the given positions, coordinates,
/// and values buffer that reside on the device directly to the given sparse
/// matrix descriptor in csr format.
///
/// If the `async` keyword is present, the op is executed asynchronously (i.e.
/// it does not block until the execution has finished on the device). In
/// that case, it returns a `!gpu.async.token` in addition to the environment.
///
/// Example:
///
/// ```mlir
/// %token = gpu.set_csr_pointers async [%dep] %positions, %coordinates, %values
///       : memref<?xf32>, memref<?xindex>, memref<?xindex>
/// ```
#[mlir::op("gpu.set_csr_pointers", format = "custom<AsyncDependencies>(type($asyncToken), $asyncDependencies) $spmat `,` $positions `,` $coordinates `,` $values attr-dict `:` type($positions) `,` type($coordinates) `,` type($values)", results(async_token))]
pub struct SetCsrPointersOp<'a> {
    #[slot(async_dependencies_ty, name = "asyncDependencies")]
    pub async_dependencies: Vec<ValueId>,
    #[slot(spmat_ty)]
    pub spmat: ValueId,
    #[slot(positions_ty)]
    pub positions: ValueId,
    #[slot(coordinates_ty)]
    pub coordinates: ValueId,
    #[slot(values_ty)]
    pub values: ValueId,
    #[dtype(is = "!gpu.async.token")]
    pub async_dependencies_ty: Type<'a>,
    #[dtype(is = "!gpu.sparse.spmat_handle")]
    pub spmat_ty: Type<'a>,
    pub positions_ty: Type<'a>,
    pub coordinates_ty: Type<'a>,
    pub values_ty: Type<'a>,
    #[dtype(name = "asyncToken", is = "!gpu.async.token")]
    pub async_token: Vec<Type<'a>>,
}
