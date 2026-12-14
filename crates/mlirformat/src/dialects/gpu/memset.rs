use super::*;

#[mlir::op(
    "gpu.memset",
    format = "async($asyncToken, $asyncDependencies) $dst`,` $value `:` type($dst)`,` type($value) attr-dict",
    traits(Writes(dst), AnyTypeOf<GPU_AsyncToken>(async_dependencies, async_token), AnyMemRef(dst))
)]
pub struct MemsetOp {
    #[name = "asyncDependencies"]
    #[dtype(is = "!gpu.async.token")]
    pub async_dependencies: Vec<ValueId>,
    pub dst: ValueId,
    pub value: ValueId,
    #[name = "asyncToken"]
    #[dtype(is = "!gpu.async.token")]
    pub async_token: Option<Type<'static>>,
}
