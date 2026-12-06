use super::*;

#[mlir::op(
    "gpu.dynamic_shared_memory",
    format = "attr-dict `:` type($resultMemref)",
    results(result_memref),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct DynamicSharedMemoryOp {
    #[dtype(name = "resultMemref")]
    pub result_memref: Type<'static>,
}
