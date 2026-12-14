use super::*;

#[mlir::op(
    "gpu.spgemm_destroy_descr",
    format = "async($asyncToken, $asyncDependencies) $desc attr-dict",
    traits(AnyTypeOf<GPU_AsyncToken>(async_dependencies, async_token), AnyTypeOf<GPU_SparseSpGEMMOpHandle>(desc))
)]
pub struct SpGEMMDestroyDescrOp {
    #[name = "asyncDependencies"]
    #[dtype(is = "!gpu.async.token")]
    pub async_dependencies: Vec<ValueId>,
    #[dtype(is = "!gpu.sparse.spgemmop_handle")]
    pub desc: ValueId,
    #[name = "asyncToken"]
    #[dtype(is = "!gpu.async.token")]
    pub async_token: Option<Type<'static>>,
}
