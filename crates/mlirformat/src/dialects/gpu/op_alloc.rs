use super::*;

#[mlir::op(
    "gpu.alloc",
    format = "async($asyncToken, $asyncDependencies) (` ` `host_shared` $hostShared^)? ` ` `(` $dynamicSizes `)` (`` `[` $symbolOperands^ `]`)? attr-dict `:` type($memref)",
    results(
        memref,
        async_token
    ),
    traits(AttrSizedOperandSegments)
)]
pub struct AllocOp {
    #[slot(async_dependencies_ty, name = "asyncDependencies")]
    pub async_dependencies: Vec<ValueId>,
    #[slot(dynamic_sizes_ty, name = "dynamicSizes")]
    pub dynamic_sizes: Vec<ValueId>,
    #[slot(symbol_operands_ty, name = "symbolOperands")]
    pub symbol_operands: Vec<ValueId>,
    #[attr(name = "hostShared")]
    pub host_shared: bool,
    #[dtype(is = "!gpu.async.token")]
    pub async_dependencies_ty: Type<'static>,
    #[dtype(is = index)]
    pub dynamic_sizes_ty: Type<'static>,
    #[dtype(is = index)]
    pub symbol_operands_ty: Type<'static>,
    pub memref: Type<'static>,
    #[dtype(name = "asyncToken", is = "!gpu.async.token")]
    pub async_token: Vec<Type<'static>>,
}
