use super::*;

/// `cldemote`（内存）
#[mlir::op(
    "x86.cldemote_m",
    asmfmt = "cldemote $addr:m8",
    mcfmt = "0F 1C /0(addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct CldemoteM {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
}
