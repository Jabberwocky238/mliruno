use super::*;

/// `setzup`（内存）
#[mlir::op(
    "x86.setzup_m",
    asmfmt = "setzup $addr:m8",
    mcfmt = "EVEX.128.F2.MAP4.W0.ND 4A /0(addr) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct SetzupM {
    pub flags: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
}
