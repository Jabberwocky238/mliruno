use super::*;

#[mlir::op(
    "gpu.dynamic_shared_memory",
    format = "attr-dict `:` type($resultMemref)",
    traits(Pure, AnyTypeOf<GPU_DynamicSharedMemRef>(result_memref)),
    verify(DynamicSharedMemory(result_memref))
)]
pub struct DynamicSharedMemoryOp {
    #[name = "resultMemref"]
    pub result_memref: Ty,
}
