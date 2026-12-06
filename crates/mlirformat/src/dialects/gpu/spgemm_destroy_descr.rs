use super::*;

#[mlir::op(
    "gpu.spgemm_destroy_descr",
    format = "async($asyncToken, $asyncDependencies) $desc attr-dict",
    results(async_token)
)]
pub struct SpGEMMDestroyDescrOp {
    #[slot(async_dependencies_ty, name = "asyncDependencies")]
    pub async_dependencies: Vec<ValueId>,
    #[slot(desc_ty)]
    pub desc: ValueId,
    #[dtype(is = "!gpu.async.token")]
    pub async_dependencies_ty: Type<'static>,
    #[dtype(is = "!gpu.sparse.spgemmop_handle")]
    pub desc_ty: Type<'static>,
    #[dtype(name = "asyncToken", is = "!gpu.async.token")]
    pub async_token: Vec<Type<'static>>,
}
