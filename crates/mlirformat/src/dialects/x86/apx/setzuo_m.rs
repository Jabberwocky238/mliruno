use super::*;

/// `setzuo`（内存）
#[mlir::op(
    "x86.setzuo_m",
    asmfmt = "setzuo $addr:m8",
    mcfmt = "EVEX.128.F2.MAP4.W0.ND 40 /0(addr) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct SetzuoM {
    pub flags: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
}
