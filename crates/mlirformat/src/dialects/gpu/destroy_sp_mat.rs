use super::*;

#[mlir::op(
    "gpu.destroy_sp_mat",
    format = "async($asyncToken, $asyncDependencies) $spmat attr-dict",
    results(async_token)
)]
pub struct DestroySpMatOp {
    #[slot(async_dependencies_ty, name = "asyncDependencies")]
    pub async_dependencies: Vec<ValueId>,
    #[slot(spmat_ty)]
    pub spmat: ValueId,
    #[dtype(is = "!gpu.async.token")]
    pub async_dependencies_ty: Type<'static>,
    #[dtype(is = "!gpu.sparse.spmat_handle")]
    pub spmat_ty: Type<'static>,
    #[dtype(name = "asyncToken", is = "!gpu.async.token")]
    pub async_token: Vec<Type<'static>>,
}
