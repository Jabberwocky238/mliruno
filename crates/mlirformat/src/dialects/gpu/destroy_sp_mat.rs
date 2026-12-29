use super::*;

#[mlir::op(
    "gpu.destroy_sp_mat",
    format = "async($asyncToken, $asyncDependencies) $spmat attr-dict",
    traits(AnyTypeOf<GPU_AsyncToken>(async_dependencies, async_token), AnyTypeOf<GPU_SparseSpMatHandle>(spmat))
)]
pub struct DestroySpMatOp {
    #[name = "asyncDependencies"]
    #[dtype(is = AsyncToken)]
    pub async_dependencies: Vec<ValueId>,
    #[dtype(is = SparseSpMatHandle)]
    pub spmat: ValueId,
    #[name = "asyncToken"]
    #[dtype(is = AsyncToken)]
    pub async_token: Option<Ty>,
}
