use super::*;

#[mlir::op(
    "gpu.dynamic_shared_memory",
    format = "attr-dict `:` type($resultMemref)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, AnyTypeOf<GPU_DynamicSharedMemRef>(result_memref), DynamicSharedMemory(result_memref))
)]
pub struct DynamicSharedMemoryOp {
    #[name = "resultMemref"]
    pub result_memref: Type<'static>,
}
