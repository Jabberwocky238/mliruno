use super::*;

#[mlir::op(
    "gpu.destroy_sp_mat",
    format = "async($asyncToken, $asyncDependencies) $spmat attr-dict",
)]
pub struct DestroySpMatOp {
    #[name = "asyncDependencies"]
    #[dtype(is = "!gpu.async.token")]
    pub async_dependencies: Vec<ValueId>,
    #[dtype(is = "!gpu.sparse.spmat_handle")]
    pub spmat: ValueId,
    #[name = "asyncToken"]
    #[dtype(is = "!gpu.async.token")]
    pub async_token: Vec<Type<'static>>,
}
