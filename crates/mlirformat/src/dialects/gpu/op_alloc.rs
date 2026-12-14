use super::*;

#[mlir::op(
    "gpu.alloc",
    format = "async($asyncToken, $asyncDependencies) (` ` `host_shared` $hostShared^)? ` ` `(` $dynamicSizes `)` (`` `[` $symbolOperands^ `]`)? attr-dict `:` type($memref)",
    traits(AttrSizedOperandSegments, Allocates(memref), Index(dynamic_sizes, symbol_operands), DynamicSizes(dynamic_sizes, memref), GpuAllocSymbols(symbol_operands, memref))
)]
pub struct AllocOp {
    #[name = "asyncDependencies"]
    #[dtype(is = "!gpu.async.token")]
    pub async_dependencies: Vec<ValueId>,
    #[name = "dynamicSizes"]
    #[dtype(is = index)]
    pub dynamic_sizes: Vec<ValueId>,
    #[name = "symbolOperands"]
    #[dtype(is = index)]
    pub symbol_operands: Vec<ValueId>,
    #[name = "hostShared"]
    pub host_shared: bool,
    pub memref: Type<'static>,
    #[name = "asyncToken"]
    #[dtype(is = "!gpu.async.token")]
    pub async_token: Option<Type<'static>>,
}
