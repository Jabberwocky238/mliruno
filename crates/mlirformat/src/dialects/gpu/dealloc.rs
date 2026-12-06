use super::*;

#[mlir::op(
    "gpu.dealloc",
    format = "async($asyncToken, $asyncDependencies) $memref attr-dict `:` type($memref)",
    results(async_token)
)]
pub struct DeallocOp {
    #[slot(async_dependencies_ty, name = "asyncDependencies")]
    pub async_dependencies: Vec<ValueId>,
    #[slot(memref_ty)]
    pub memref: ValueId,
    #[dtype(is = "!gpu.async.token")]
    pub async_dependencies_ty: Type<'static>,
    pub memref_ty: Type<'static>,
    #[dtype(name = "asyncToken", is = "!gpu.async.token")]
    pub async_token: Vec<Type<'static>>,
}
