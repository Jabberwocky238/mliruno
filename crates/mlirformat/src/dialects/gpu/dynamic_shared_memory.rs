use super::*;

#[mlir::op(
    "gpu.dynamic_shared_memory",
    format = "attr-dict `:` type($resultMemref)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct DynamicSharedMemoryOp {
    #[name = "resultMemref"]
    #[dtype]
    pub result_memref: Type<'static>,
}
