use crate::mlir;

/// 上游 `Tcgen05CpMulticast`：`#nvvm.tcgen05_cp_multicast<none>`
#[mlir::attr(
    "nvvm.tcgen05_cp_multicast",
    format = "`<` $value `>`"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum Tcgen05CpMulticast {
    none,
    warpx2_02_13,
    warpx2_01_23,
    warpx4,
}
