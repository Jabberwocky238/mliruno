use crate::mlir;

/// 上游 `TensormapInterleaveLayout`：`#nvvm.tensormap_interleave_layout<no_interleave>`
#[mlir::attr(
    "nvvm.tensormap_interleave_layout",
    format = "`<` $value `>`"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum TensormapInterleaveLayout {
    no_interleave,
    b16,
    b32,
}
