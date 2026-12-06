use super::*;

#[mlir::op(
    "gpu.wait",
    format = "async($asyncToken, $asyncDependencies) attr-dict",
    results(async_token)
)]
pub struct WaitOp {
    #[slot(async_dependencies_ty, name = "asyncDependencies")]
    pub async_dependencies: Vec<ValueId>,
    #[dtype(is = "!gpu.async.token")]
    pub async_dependencies_ty: Type<'static>,
    #[dtype(name = "asyncToken", is = "!gpu.async.token")]
    pub async_token: Vec<Type<'static>>,
}
