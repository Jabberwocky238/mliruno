use crate::mlir;

/// 上游 `WGMMATypes`：`#nvvm.wgmma_type<f16>`
#[mlir::attr(
    "nvvm.wgmma_type",
    format = "`<` $value `>`"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum WGMMATypes {
    f16,
    tf32,
    u8,
    s8,
    b1,
    bf16,
    e4m3,
    e5m2,
    f32,
    s32,
}
