#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `amdgpu.tensor_store_from_lds`: Store tensors from LDS to global memory.
///
/// Store tensors of up to five dimensions from LDS to global memory.
///
/// This operation was introduced in gfx1250.
#[mlir::op("amdgpu.tensor_store_from_lds", format = "$desc attr-dict `:` qualified(type($desc))", effects(write(op), read(op)))]
pub struct TensorStoreFromLDSOp<'a> {
    #[slot(desc_ty)]
    pub desc: ValueId,
    #[dtype(is = "!amdgpu.tdm_descriptor")]
    pub desc_ty: Type<'a>,
}
