use super::*;

/// `setzunp`（内存）
#[mlir::op(
    "x86.setzunp_m",
    asmfmt = "setzunp $addr:m8",
    mcfmt = "EVEX.128.F2.MAP4.W0.ND 4B /0(addr) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct SetzunpM {
    pub flags: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
}
