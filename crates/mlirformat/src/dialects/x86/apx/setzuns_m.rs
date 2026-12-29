use super::*;

/// `setzuns`（内存）
#[mlir::op(
    "x86.setzuns_m",
    asmfmt = "setzuns $addr:m8",
    mcfmt = "EVEX.128.F2.MAP4.W0.ND 49 /0(addr) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct SetzunsM {
    pub flags: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
}
