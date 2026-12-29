use mlircontext::Attr;

use crate::mlir;

/// 一组 mbarrier
#[mlir::ty(
    "nvgpu.mbarrier.group",
    format = "`<` struct(params) `>`"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_snake_case)]
pub struct MBarrierGroupType {
    pub memorySpace: Attr,
    #[param(default = 1)]
    pub num_barriers: u32,
}
