use super::*;

#[mlir::op(
    "gpu.spgemm_destroy_descr",
    format = "async($asyncToken, $asyncDependencies) $desc attr-dict",
)]
pub struct SpGEMMDestroyDescrOp {
    #[name = "asyncDependencies"]
    #[dtype(is = "!gpu.async.token")]
    pub async_dependencies: Vec<ValueId>,
    #[dtype(is = "!gpu.sparse.spgemmop_handle")]
    pub desc: ValueId,
    #[name = "asyncToken"]
    #[dtype(is = "!gpu.async.token")]
    pub async_token: Vec<Type<'static>>,
}
