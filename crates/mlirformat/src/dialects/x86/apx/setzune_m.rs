use super::*;

/// `setzune`（内存）
#[mlir::op(
    "x86.setzune_m",
    asmfmt = "setzune $addr:m8",
    mcfmt = "EVEX.128.F2.MAP4.W0.ND 45 /0(addr) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct SetzuneM {
    pub flags: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
}
