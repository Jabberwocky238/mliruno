use super::*;

/// Store tensors from LDS to global memory.
#[mlir::op(
    "amdgpu.tensor_store_from_lds",
    format = "$desc attr-dict `:` qualified(type($desc))",
    traits(AnyTypeOf<AMDGPU_TDMDescriptorType>(desc))
)]
pub struct TensorStoreFromLDSOp {
    pub desc: ValueId,
}
