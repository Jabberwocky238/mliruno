use crate::mlir;

/// 上游 `TensormapSwizzleAtomicity`：`#nvvm.tensormap_swizzle_atomicity<b16>`
#[mlir::attr(
    "nvvm.tensormap_swizzle_atomicity",
    format = "`<` $value `>`"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum TensormapSwizzleAtomicity {
    b16,
    b32,
    b32_flip_b8,
    b64,
}
