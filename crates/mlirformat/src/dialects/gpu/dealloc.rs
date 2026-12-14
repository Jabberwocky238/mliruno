use super::*;

#[mlir::op(
    "gpu.dealloc",
    format = "async($asyncToken, $asyncDependencies) $memref attr-dict `:` type($memref)",
    traits(Frees(memref))
)]
pub struct DeallocOp {
    #[name = "asyncDependencies"]
    #[dtype(is = "!gpu.async.token")]
    pub async_dependencies: Vec<ValueId>,
    pub memref: ValueId,
    #[name = "asyncToken"]
    #[dtype(is = "!gpu.async.token")]
    pub async_token: Option<Type<'static>>,
}
