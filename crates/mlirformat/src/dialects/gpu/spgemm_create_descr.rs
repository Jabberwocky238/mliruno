use super::*;

#[mlir::op(
    "gpu.spgemm_create_descr",
    format = "async($asyncToken, $asyncDependencies) attr-dict",
)]
pub struct SpGEMMCreateDescrOp {
    #[name = "asyncDependencies"]
    #[dtype(is = "!gpu.async.token")]
    pub async_dependencies: Vec<ValueId>,
    #[dtype(is = "!gpu.sparse.spgemmop_handle")]
    pub desc: Type<'static>,
    #[dtype(name = "asyncToken", is = "!gpu.async.token")]
    pub async_token: Vec<Type<'static>>,
}
