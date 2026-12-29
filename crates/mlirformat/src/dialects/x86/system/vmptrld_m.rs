use super::*;

/// `vmptrld`（内存）
#[mlir::op(
    "x86.vmptrld_m",
    asmfmt = "vmptrld $addr:m64",
    mcfmt = "0F C7 /6(addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VmptrldM {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
}
