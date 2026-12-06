use super::*;

#[mlir::op(
    "gpu.create_2to4_spmat",
    format = "async($asyncToken, $asyncDependencies) `{` $pruneFlag `}` $rows `,` $cols `,` $memref attr-dict `:` type($memref)",
)]
pub struct Create2To4SpMatOp {
    #[name = "asyncDependencies"]
    #[dtype(is = "!gpu.async.token")]
    pub async_dependencies: Vec<ValueId>,
    #[dtype(is = index)]
    pub rows: ValueId,
    #[dtype(is = index)]
    pub cols: ValueId,
    pub memref: ValueId,
    #[attr(name = "pruneFlag", dialect = "gpu<prune_2to4_spmat_flag", default = "PRUNE_AND_CHECK")]
    pub prune_flag: Option<Attribute<'static>>,
    #[dtype(name = "spMat", is = "!gpu.sparse.spmat_handle")]
    pub sp_mat: Type<'static>,
    #[dtype(name = "asyncToken", is = "!gpu.async.token")]
    pub async_token: Vec<Type<'static>>,
}
