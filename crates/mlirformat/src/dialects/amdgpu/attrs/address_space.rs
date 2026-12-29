use crate::mlir;

/// 上游 `AddressSpace`：`#amdgpu.address_space<fat_raw_buffer>`
#[mlir::attr(
    "amdgpu.address_space",
    format = "`<` $value `>`"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum AddressSpace {
    fat_raw_buffer,
    buffer_rsrc,
    fat_structured_buffer,
}
