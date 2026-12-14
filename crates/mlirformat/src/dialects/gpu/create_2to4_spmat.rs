use super::*;

#[mlir::op(
    "gpu.create_2to4_spmat",
    format = "async($asyncToken, $asyncDependencies) `{` $pruneFlag `}` $rows `,` $cols `,` $memref attr-dict `:` type($memref)",
    traits(AnyTypeOf<GPU_AsyncToken>(async_dependencies, async_token), Index(rows, cols), AnyMemRef(memref), AnyTypeOf<GPU_SparseSpMatHandle>(sp_mat))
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
    #[name = "pruneFlag"]
    #[attr(dialect = "gpu<prune_2to4_spmat_flag", default = "PRUNE_AND_CHECK")]
    pub prune_flag: Option<Attribute<'static>>,
    #[name = "spMat"]
    #[dtype(is = "!gpu.sparse.spmat_handle")]
    pub sp_mat: Type<'static>,
    #[name = "asyncToken"]
    #[dtype(is = "!gpu.async.token")]
    pub async_token: Option<Type<'static>>,
}
