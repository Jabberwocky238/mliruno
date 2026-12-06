use super::*;

#[mlir::op(
    "gpu.spgemm_create_descr",
    format = "async($asyncToken, $asyncDependencies) attr-dict",
    results(
        desc,
        async_token
    )
)]
pub struct SpGEMMCreateDescrOp {
    #[slot(async_dependencies_ty, name = "asyncDependencies")]
    pub async_dependencies: Vec<ValueId>,
    #[dtype(is = "!gpu.async.token")]
    pub async_dependencies_ty: Type<'static>,
    #[dtype(is = "!gpu.sparse.spgemmop_handle")]
    pub desc: Type<'static>,
    #[dtype(name = "asyncToken", is = "!gpu.async.token")]
    pub async_token: Vec<Type<'static>>,
}
