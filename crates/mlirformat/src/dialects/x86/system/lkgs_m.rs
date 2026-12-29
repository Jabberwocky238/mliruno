use super::*;

/// `lkgs`（内存）
#[mlir::op(
    "x86.lkgs_m",
    asmfmt = "lkgs $addr:m16",
    mcfmt = "F2 0F 00 /6(addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct LkgsM {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
}
