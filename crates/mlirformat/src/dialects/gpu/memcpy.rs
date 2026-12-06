use super::*;

#[mlir::op(
    "gpu.memcpy",
    format = "async($asyncToken, $asyncDependencies) $dst`,` $src `:` type($dst)`,` type($src) attr-dict",
    results(async_token)
)]
pub struct MemcpyOp {
    #[slot(async_dependencies_ty, name = "asyncDependencies")]
    pub async_dependencies: Vec<ValueId>,
    #[slot(dst_ty)]
    pub dst: ValueId,
    #[slot(src_ty)]
    pub src: ValueId,
    #[dtype(is = "!gpu.async.token")]
    pub async_dependencies_ty: Type<'static>,
    pub dst_ty: Type<'static>,
    pub src_ty: Type<'static>,
    #[dtype(name = "asyncToken", is = "!gpu.async.token")]
    pub async_token: Vec<Type<'static>>,
}
