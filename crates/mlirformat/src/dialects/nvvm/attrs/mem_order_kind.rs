use crate::mlir;

/// 上游 `MemOrderKind`：`#nvvm.mem_order<weak>`
#[mlir::attr(
    "nvvm.mem_order",
    format = "`<` $value `>`"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum MemOrderKind {
    weak,
    relaxed,
    acquire,
    release,
    acq_rel,
    sc,
    mmio,
    volatile,
}
