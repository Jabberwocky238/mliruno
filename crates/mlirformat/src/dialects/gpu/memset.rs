use super::*;

#[mlir::op(
    "gpu.memset",
    format = "async($asyncToken, $asyncDependencies) $dst`,` $value `:` type($dst)`,` type($value) attr-dict",
    results(async_token)
)]
pub struct MemsetOp {
    #[slot(async_dependencies_ty, name = "asyncDependencies")]
    pub async_dependencies: Vec<ValueId>,
    #[slot(dst_ty)]
    pub dst: ValueId,
    #[slot(value_ty)]
    pub value: ValueId,
    #[dtype(is = "!gpu.async.token")]
    pub async_dependencies_ty: Type<'static>,
    pub dst_ty: Type<'static>,
    pub value_ty: Type<'static>,
    #[dtype(name = "asyncToken", is = "!gpu.async.token")]
    pub async_token: Vec<Type<'static>>,
}
