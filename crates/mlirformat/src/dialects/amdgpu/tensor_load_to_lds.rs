#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `amdgpu.tensor_load_to_lds`: Load tensors from global memory to LDS.
///
/// Load tensors of up to five dimensions from global memory to LDS.
///
/// This operation was introduced in gfx1250.
#[mlir::op("amdgpu.tensor_load_to_lds", format = "$desc attr-dict `:` qualified(type($desc))", effects(write(op), read(op)))]
pub struct TensorLoadToLDSOp<'a> {
    #[slot(desc_ty)]
    pub desc: ValueId,
    #[dtype(is = "!amdgpu.tdm_descriptor")]
    pub desc_ty: Type<'a>,
}
