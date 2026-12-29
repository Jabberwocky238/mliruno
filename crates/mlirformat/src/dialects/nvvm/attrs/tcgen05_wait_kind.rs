use crate::mlir;

/// 上游 `Tcgen05WaitKind`：`#nvvm.tcgen05_wait<load>`
#[mlir::attr(
    "nvvm.tcgen05_wait",
    format = "`<` $value `>`"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum Tcgen05WaitKind {
    load,
    store,
}
