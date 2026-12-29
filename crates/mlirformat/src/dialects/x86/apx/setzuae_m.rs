use super::*;

/// `setzuae`（内存）
#[mlir::op(
    "x86.setzuae_m",
    asmfmt = "setzuae $addr:m8",
    mcfmt = "EVEX.128.F2.MAP4.W0.ND 43 /0(addr) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct SetzuaeM {
    pub flags: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
}
