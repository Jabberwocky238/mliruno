use super::*;

/// Load tensors from global memory to LDS.
#[mlir::op(
    "amdgpu.tensor_load_to_lds",
    format = "$desc attr-dict `:` qualified(type($desc))",
    traits(AnyTypeOf<AMDGPU_TDMDescriptorType>(desc))
)]
pub struct TensorLoadToLDSOp {
    pub desc: ValueId,
}
