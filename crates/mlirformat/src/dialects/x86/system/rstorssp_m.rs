use super::*;

/// `rstorssp`（内存）
#[mlir::op(
    "x86.rstorssp_m",
    asmfmt = "rstorssp $addr:m32",
    mcfmt = "F3 0F 01 /5(addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct RstorsspM {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
}
