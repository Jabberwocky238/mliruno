use crate::mlir;

/// 上游 `Tcgen05MMACollectorBBuffer`：`#nvvm.tcgen05_mma_collectorb<b0>`
#[mlir::attr(
    "nvvm.tcgen05_mma_collectorb",
    format = "`<` $value `>`"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum Tcgen05MMACollectorBBuffer {
    b0,
    b1,
    b2,
    b3,
}
