use crate::mlir;

/// 上游 `Tcgen05FenceKind`：`#nvvm.tcgen05_fence<before>`
#[mlir::attr(
    "nvvm.tcgen05_fence",
    format = "`<` $value `>`"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum Tcgen05FenceKind {
    before,
    after,
}
