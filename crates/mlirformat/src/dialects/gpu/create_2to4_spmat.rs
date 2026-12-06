use super::*;

#[mlir::op(
    "gpu.create_2to4_spmat",
    format = "async($asyncToken, $asyncDependencies) `{` $pruneFlag `}` $rows `,` $cols `,` $memref attr-dict `:` type($memref)",
    results(
        sp_mat,
        async_token
    )
)]
pub struct Create2To4SpMatOp {
    #[slot(async_dependencies_ty, name = "asyncDependencies")]
    pub async_dependencies: Vec<ValueId>,
    #[slot(rows_ty)]
    pub rows: ValueId,
    #[slot(cols_ty)]
    pub cols: ValueId,
    #[slot(memref_ty)]
    pub memref: ValueId,
    #[attr(name = "pruneFlag", dialect = "gpu<prune_2to4_spmat_flag", default = "PRUNE_AND_CHECK")]
    pub prune_flag: Option<Attribute<'static>>,
    #[dtype(is = "!gpu.async.token")]
    pub async_dependencies_ty: Type<'static>,
    #[dtype(is = index)]
    pub rows_ty: Type<'static>,
    #[dtype(is = index)]
    pub cols_ty: Type<'static>,
    pub memref_ty: Type<'static>,
    #[dtype(name = "spMat", is = "!gpu.sparse.spmat_handle")]
    pub sp_mat: Type<'static>,
    #[dtype(name = "asyncToken", is = "!gpu.async.token")]
    pub async_token: Vec<Type<'static>>,
}
