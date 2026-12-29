use super::*;

#[mlir::op(
    "gpu.create_2to4_spmat",
    format = "async($asyncToken, $asyncDependencies) `{` $pruneFlag `}` $rows `,` $cols `,` $memref attr-dict `:` type($memref)",
    traits(AnyTypeOf<GPU_AsyncToken>(async_dependencies, async_token), Index(rows, cols), AnyMemRef(memref), AnyTypeOf<GPU_SparseSpMatHandle>(sp_mat))
)]
pub struct Create2To4SpMatOp {
    #[name = "asyncDependencies"]
    #[dtype(is = AsyncToken)]
    pub async_dependencies: Vec<ValueId>,
    #[dtype(is = index)]
    pub rows: ValueId,
    #[dtype(is = index)]
    pub cols: ValueId,
    pub memref: ValueId,
    #[name = "pruneFlag"]
    #[attr(default = "PRUNE_AND_CHECK")]
    pub prune_flag: Option<Prune2To4SpMatFlag>,
    #[name = "spMat"]
    #[dtype(is = SparseSpMatHandle)]
    pub sp_mat: Ty,
    #[name = "asyncToken"]
    #[dtype(is = AsyncToken)]
    pub async_token: Option<Ty>,
}
