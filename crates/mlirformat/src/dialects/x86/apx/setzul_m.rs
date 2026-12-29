use super::*;

/// `setzul`（内存）
#[mlir::op(
    "x86.setzul_m",
    asmfmt = "setzul $addr:m8",
    mcfmt = "EVEX.128.F2.MAP4.W0.ND 4C /0(addr) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct SetzulM {
    pub flags: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
}
