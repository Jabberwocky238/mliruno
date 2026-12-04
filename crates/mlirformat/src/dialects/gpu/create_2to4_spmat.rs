#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `gpu.create_2to4_spmat`: Create sparse matrix with 2:4 sparsity operation
///
/// The `gpu.create_2to4_spmat` operation initializes a sparse matrix in dense
/// format with 2:4 sparsity.
/// The buffers must already be copied from the host to the device prior to
/// using this operation. The operation returns a handle to the sparse
/// matrix descriptor.
///
/// If the `async` keyword is present, the op is executed asynchronously (i.e.
/// it does not block until the execution has finished on the device). In
/// that case, it returns a !gpu.async.token in addition to the environment.
///
/// Example:
///
/// ```mlir
/// %spmat, %token = gpu.create_2to4_spmat async [%dep] {PRUNE_AND_CHECK} %rows, %cols, %mem: memref<?xf64>
/// ```
#[mlir::op("gpu.create_2to4_spmat", format = "custom<AsyncDependencies>(type($asyncToken), $asyncDependencies) `{` $pruneFlag `}` $rows `,` $cols `,` $memref attr-dict `:` type($memref)", results(sp_mat, async_token), ods("pruneFlag" = C::DialectCases("gpu.prune_2to4_spmat_flag", Pick::OneOf(&["NONE", "PRUNE_ONLY", "PRUNE_AND_CHECK"]))))]
pub struct Create2To4SpMatOp<'a> {
    #[slot(async_dependencies_ty, name = "asyncDependencies")]
    pub async_dependencies: Vec<ValueId>,
    #[slot(rows_ty)]
    pub rows: ValueId,
    #[slot(cols_ty)]
    pub cols: ValueId,
    #[slot(memref_ty)]
    pub memref: ValueId,
    #[attr(name = "pruneFlag", dialect = "gpu<prune_2to4_spmat_flag", default = "PRUNE_AND_CHECK")]
    pub prune_flag: Option<Attribute<'a>>,
    #[dtype(is = "!gpu.async.token")]
    pub async_dependencies_ty: Type<'a>,
    #[dtype(is = index)]
    pub rows_ty: Type<'a>,
    #[dtype(is = index)]
    pub cols_ty: Type<'a>,
    pub memref_ty: Type<'a>,
    #[dtype(is = "!gpu.sparse.spmat_handle")]
    pub sp_mat: Type<'a>,
    #[dtype(name = "asyncToken", is = "!gpu.async.token")]
    pub async_token: Vec<Type<'a>>,
}
