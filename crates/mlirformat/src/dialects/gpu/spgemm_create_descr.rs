use super::*;

#[mlir::op(
    "gpu.spgemm_create_descr",
    format = "async($asyncToken, $asyncDependencies) attr-dict",
    traits(AnyTypeOf<GPU_AsyncToken>(async_dependencies, async_token), AnyTypeOf<GPU_SparseSpGEMMOpHandle>(desc))
)]
pub struct SpGEMMCreateDescrOp {
    #[name = "asyncDependencies"]
    #[dtype(is = "!gpu.async.token")]
    pub async_dependencies: Vec<ValueId>,
    #[dtype(is = "!gpu.sparse.spgemmop_handle")]
    pub desc: Type<'static>,
    #[name = "asyncToken"]
    #[dtype(is = "!gpu.async.token")]
    pub async_token: Option<Type<'static>>,
}
