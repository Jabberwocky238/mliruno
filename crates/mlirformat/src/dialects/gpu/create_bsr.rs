use super::*;

#[mlir::op(
    "gpu.create_bsr",
    format = "async($asyncToken, $asyncDependencies) $brows `,` $bcols `,` $bnnz `,` $rBlockSize `,` $cBlockSize `,` $bRowPos `,` $bColIdxs `,` $values attr-dict `:` type($bRowPos) `,` type($bColIdxs) `,` type($values)",
    results(
        spmat,
        async_token
    )
)]
pub struct CreateBsrOp {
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
    pub async_dependencies_ty: Type<'static>,
    #[dtype(is = index)]
    pub brows_ty: Type<'static>,
    #[dtype(is = index)]
    pub bcols_ty: Type<'static>,
    #[dtype(is = index)]
    pub bnnz_ty: Type<'static>,
    #[dtype(is = index)]
    pub r_block_size_ty: Type<'static>,
    #[dtype(is = index)]
    pub c_block_size_ty: Type<'static>,
    pub b_row_pos_ty: Type<'static>,
    pub b_col_idxs_ty: Type<'static>,
    pub values_ty: Type<'static>,
    #[dtype(is = "!gpu.sparse.spmat_handle")]
    pub spmat: Type<'static>,
    #[dtype(name = "asyncToken", is = "!gpu.async.token")]
    pub async_token: Vec<Type<'static>>,
}
