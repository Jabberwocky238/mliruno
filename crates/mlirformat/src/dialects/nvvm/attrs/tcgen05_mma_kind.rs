use crate::mlir;

/// 上游 `Tcgen05MMAKind`：`#nvvm.tcgen05_mma_kind<f16>`
#[mlir::attr(
    "nvvm.tcgen05_mma_kind",
    format = "`<` $value `>`"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum Tcgen05MMAKind {
    f16,
    tf32,
    f8f6f4,
    i8,
    mxf8f6f4,
    mxf4,
    mxf4nvf4,
}
