use super::*;

#[mlir::op(
    "gpu.create_bsr",
    format = "async($asyncToken, $asyncDependencies) $brows `,` $bcols `,` $bnnz `,` $rBlockSize `,` $cBlockSize `,` $bRowPos `,` $bColIdxs `,` $values attr-dict `:` type($bRowPos) `,` type($bColIdxs) `,` type($values)",
)]
pub struct CreateBsrOp {
    #[name = "asyncDependencies"]
    #[dtype(is = "!gpu.async.token")]
    pub async_dependencies: Vec<ValueId>,
    #[dtype(is = index)]
    pub brows: ValueId,
    #[dtype(is = index)]
    pub bcols: ValueId,
    #[dtype(is = index)]
    pub bnnz: ValueId,
    #[name = "rBlockSize"]
    #[dtype(is = index)]
    pub r_block_size: ValueId,
    #[name = "cBlockSize"]
    #[dtype(is = index)]
    pub c_block_size: ValueId,
    #[name = "bRowPos"]
    pub b_row_pos: ValueId,
    #[name = "bColIdxs"]
    pub b_col_idxs: ValueId,
    pub values: ValueId,
    #[dtype(is = "!gpu.sparse.spmat_handle")]
    pub spmat: Type<'static>,
    #[name = "asyncToken"]
    #[dtype(is = "!gpu.async.token")]
    pub async_token: Vec<Type<'static>>,
}
