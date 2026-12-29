use super::*;

/// `setzuno`（内存）
#[mlir::op(
    "x86.setzuno_m",
    asmfmt = "setzuno $addr:m8",
    mcfmt = "EVEX.128.F2.MAP4.W0.ND 41 /0(addr) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct SetzunoM {
    pub flags: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
}
