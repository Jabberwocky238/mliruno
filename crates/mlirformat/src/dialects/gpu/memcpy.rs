use super::*;

#[mlir::op(
    "gpu.memcpy",
    format = "async($asyncToken, $asyncDependencies) $dst`,` $src `:` type($dst)`,` type($src) attr-dict",
    traits(Reads(src), Writes(dst), AnyTypeOf<GPU_AsyncToken>(async_dependencies, async_token), AnyMemRef(dst, src), MemcpyCompatible(dst, src))
)]
pub struct MemcpyOp {
    #[name = "asyncDependencies"]
    #[dtype(is = "!gpu.async.token")]
    pub async_dependencies: Vec<ValueId>,
    pub dst: ValueId,
    pub src: ValueId,
    #[name = "asyncToken"]
    #[dtype(is = "!gpu.async.token")]
    pub async_token: Option<Type<'static>>,
}
