use crate::mlir;

/// 张量 DMA 描述符
#[mlir::ty(
    "amdgpu.tdm_descriptor",
    format = ""
)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TDMDescriptorType;
