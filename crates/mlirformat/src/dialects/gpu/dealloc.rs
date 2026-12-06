use super::*;

#[mlir::op(
    "gpu.dealloc",
    format = "async($asyncToken, $asyncDependencies) $memref attr-dict `:` type($memref)",
)]
pub struct DeallocOp {
    #[name = "asyncDependencies"]
    #[dtype(is = "!gpu.async.token")]
    pub async_dependencies: Vec<ValueId>,
    pub memref: ValueId,
    #[dtype(name = "asyncToken", is = "!gpu.async.token")]
    pub async_token: Vec<Type<'static>>,
}
