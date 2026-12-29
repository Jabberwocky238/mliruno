use crate::mlir;

/// 上游 `TensormapSwizzleMode`：`#nvvm.tensormap_swizzle_mode<no_swizzling>`
#[mlir::attr(
    "nvvm.tensormap_swizzle_mode",
    format = "`<` $value `>`"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum TensormapSwizzleMode {
    no_swizzling,
    b32,
    b64,
    b128,
    b96,
}
