use super::*;

#[mlir::op(
    "gpu.memset",
    format = "async($asyncToken, $asyncDependencies) $dst`,` $value `:` type($dst)`,` type($value) attr-dict",
    traits(Writes(dst))
)]
pub struct MemsetOp {
    #[name = "asyncDependencies"]
    #[dtype(is = "!gpu.async.token")]
    pub async_dependencies: Vec<ValueId>,
    pub dst: ValueId,
    pub value: ValueId,
    #[name = "asyncToken"]
    #[dtype(is = "!gpu.async.token")]
    pub async_token: Vec<Type<'static>>,
}
