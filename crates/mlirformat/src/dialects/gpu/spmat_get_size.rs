use super::*;

#[mlir::op(
    "gpu.spmat_get_size",
    format = "async($asyncToken, $asyncDependencies) $spmat attr-dict",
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
    pub async_token: Vec<Type<'static>>,
}
