use super::*;

#[mlir::op(
    "gpu.wait",
    format = "async($asyncToken, $asyncDependencies) attr-dict",
)]
pub struct WaitOp {
    #[name = "asyncDependencies"]
    #[dtype(is = "!gpu.async.token")]
    pub async_dependencies: Vec<ValueId>,
    #[name = "asyncToken"]
    #[dtype(is = "!gpu.async.token")]
    pub async_token: Vec<Type<'static>>,
}
