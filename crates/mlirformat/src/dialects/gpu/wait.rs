use super::*;

#[mlir::op(
    "gpu.wait",
    format = "async($asyncToken, $asyncDependencies) attr-dict",
    traits(AnyTypeOf<GPU_AsyncToken>(async_dependencies, async_token))
)]
pub struct WaitOp {
    #[name = "asyncDependencies"]
    #[dtype(is = AsyncToken)]
    pub async_dependencies: Vec<ValueId>,
    #[name = "asyncToken"]
    #[dtype(is = AsyncToken)]
    pub async_token: Option<Ty>,
}
