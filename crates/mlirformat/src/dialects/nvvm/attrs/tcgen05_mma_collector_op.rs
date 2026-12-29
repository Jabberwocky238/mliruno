use crate::mlir;

/// 上游 `Tcgen05MMACollectorOp`：`#nvvm.tcgen05_mma_collectorop<discard>`
#[mlir::attr(
    "nvvm.tcgen05_mma_collectorop",
    format = "`<` $value `>`"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum Tcgen05MMACollectorOp {
    discard,
    lastuse,
    fill,
    #[case = "use"]
    use_,
}
