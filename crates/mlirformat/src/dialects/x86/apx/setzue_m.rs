use super::*;

/// `setzue`（内存）
#[mlir::op(
    "x86.setzue_m",
    asmfmt = "setzue $addr:m8",
    mcfmt = "EVEX.128.F2.MAP4.W0.ND 44 /0(addr) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct SetzueM {
    pub flags: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
}
