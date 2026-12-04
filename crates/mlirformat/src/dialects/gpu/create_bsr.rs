#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `gpu.create_bsr`: Create sparse matrix in BSR format operation
///
/// The `gpu.create_bsr` operation initializes a sparse matrix in BSR format
/// with the given sizes for the matrix and blocks from the given position,
/// index, and values buffers. The buffers must already be copied from the
/// host to the device prior to using this operation. The operation returns
/// a handle to the sparse matrix descriptor.
///
/// The BSR format is similar to CSR, where the column indices represent
/// two-dimensional blocks instead of a single matrix entry. Note that this
/// operation (currently) only supports storage with **square** blocks,
/// i.e., `rBlockSize == cBlockSize`.
///
/// If the `async` keyword is present, the op is executed asynchronously (i.e.
/// it does not block until the execution has finished on the device). In
/// that case, it returns a !gpu.async.token in addition to the environment.
///
/// Example:
///
/// ```mlir
/// %spmat, %token = gpu.create_bsr async [%dep]
///    %brows, %bcols, %bnnz, %rBlockSize, %cBlockSize,
///    %bRowPos, %bColIdxs, %values : memref<?xindex>, memref<?xindex>, memref<?xf64>
/// ```
#[mlir::op("gpu.create_bsr", format = "custom<AsyncDependencies>(type($asyncToken), $asyncDependencies) $brows `,` $bcols `,` $bnnz `,` $rBlockSize `,` $cBlockSize `,` $bRowPos `,` $bColIdxs `,` $values attr-dict `:` type($bRowPos) `,` type($bColIdxs) `,` type($values)", results(spmat, async_token))]
pub struct CreateBsrOp<'a> {
    #[slot(async_dependencies_ty, name = "asyncDependencies")]
    pub async_dependencies: Vec<ValueId>,
    #[slot(brows_ty)]
    pub brows: ValueId,
    #[slot(bcols_ty)]
    pub bcols: ValueId,
    #[slot(bnnz_ty)]
    pub bnnz: ValueId,
    #[slot(r_block_size_ty, name = "rBlockSize")]
    pub r_block_size: ValueId,
    #[slot(c_block_size_ty, name = "cBlockSize")]
    pub c_block_size: ValueId,
    #[slot(b_row_pos_ty, name = "bRowPos")]
    pub b_row_pos: ValueId,
    #[slot(b_col_idxs_ty, name = "bColIdxs")]
    pub b_col_idxs: ValueId,
    #[slot(values_ty)]
    pub values: ValueId,
    #[dtype(is = "!gpu.async.token")]
    pub async_dependencies_ty: Type<'a>,
    #[dtype(is = index)]
    pub brows_ty: Type<'a>,
    #[dtype(is = index)]
    pub bcols_ty: Type<'a>,
    #[dtype(is = index)]
    pub bnnz_ty: Type<'a>,
    #[dtype(is = index)]
    pub r_block_size_ty: Type<'a>,
    #[dtype(is = index)]
    pub c_block_size_ty: Type<'a>,
    pub b_row_pos_ty: Type<'a>,
    pub b_col_idxs_ty: Type<'a>,
    pub values_ty: Type<'a>,
    #[dtype(is = "!gpu.sparse.spmat_handle")]
    pub spmat: Type<'a>,
    #[dtype(name = "asyncToken", is = "!gpu.async.token")]
    pub async_token: Vec<Type<'a>>,
}
