use super::*;

#[mlir::op(
    "gpu.spmat_get_size",
    format = "async($asyncToken, $asyncDependencies) $spmat attr-dict",
    results(
        rows,
        cols,
        nnz,
        async_token
    )
)]
pub struct SpMatGetSizeOp {
    #[slot(async_dependencies_ty, name = "asyncDependencies")]
    pub async_dependencies: Vec<ValueId>,
    #[slot(spmat_ty)]
    pub spmat: ValueId,
    #[dtype(is = "!gpu.async.token")]
    pub async_dependencies_ty: Type<'static>,
    #[dtype(is = "!gpu.sparse.spmat_handle")]
    pub spmat_ty: Type<'static>,
    #[dtype(is = index)]
    pub rows: Type<'static>,
    #[dtype(is = index)]
    pub cols: Type<'static>,
    #[dtype(is = index)]
    pub nnz: Type<'static>,
    #[dtype(name = "asyncToken", is = "!gpu.async.token")]
    pub async_token: Vec<Type<'static>>,
}
