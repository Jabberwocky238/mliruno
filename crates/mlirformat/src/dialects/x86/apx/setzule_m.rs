use super::*;

/// `setzule`（内存）
#[mlir::op(
    "x86.setzule_m",
    asmfmt = "setzule $addr:m8",
    mcfmt = "EVEX.128.F2.MAP4.W0.ND 4E /0(addr) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct SetzuleM {
    pub flags: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
}
