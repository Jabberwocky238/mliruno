use super::*;

/// `invlpg`（内存）
#[mlir::op(
    "x86.invlpg_m",
    asmfmt = "invlpg $addr:m8",
    mcfmt = "0F 01 /7(addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct InvlpgM {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
}
