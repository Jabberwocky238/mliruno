use super::*;

#[mlir::op(
    "gpu.spgemm_create_descr",
    format = "async($asyncToken, $asyncDependencies) attr-dict",
    traits(AnyTypeOf<GPU_AsyncToken>(async_dependencies, async_token), AnyTypeOf<GPU_SparseSpGEMMOpHandle>(desc))
)]
pub struct SpGEMMCreateDescrOp {
    #[name = "asyncDependencies"]
    #[dtype(is = AsyncToken)]
    pub async_dependencies: Vec<ValueId>,
    #[dtype(is = SparseSpGEMMOpHandle)]
    pub desc: Ty,
    #[name = "asyncToken"]
    #[dtype(is = AsyncToken)]
    pub async_token: Option<Ty>,
}
