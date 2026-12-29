use super::*;

/// `setzuge`（内存）
#[mlir::op(
    "x86.setzuge_m",
    asmfmt = "setzuge $addr:m8",
    mcfmt = "EVEX.128.F2.MAP4.W0.ND 4D /0(addr) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct SetzugeM {
    pub flags: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
}
