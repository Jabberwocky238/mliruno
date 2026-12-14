use super::*;

#[mlir::op(
    "gpu.spmat_get_size",
    format = "async($asyncToken, $asyncDependencies) $spmat attr-dict",
    traits(AnyTypeOf<GPU_AsyncToken>(async_dependencies, async_token), AnyTypeOf<GPU_SparseSpMatHandle>(spmat), Index(rows, cols, nnz))
)]
pub struct SpMatGetSizeOp {
    #[name = "asyncDependencies"]
    #[dtype(is = "!gpu.async.token")]
    pub async_dependencies: Vec<ValueId>,
    #[dtype(is = "!gpu.sparse.spmat_handle")]
    pub spmat: ValueId,
    #[dtype(is = index)]
    pub rows: Type<'static>,
    #[dtype(is = index)]
    pub cols: Type<'static>,
    #[dtype(is = index)]
    pub nnz: Type<'static>,
    #[name = "asyncToken"]
    #[dtype(is = "!gpu.async.token")]
    pub async_token: Option<Type<'static>>,
}
