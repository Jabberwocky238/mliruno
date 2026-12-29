use super::*;

/// `setzube`（内存）
#[mlir::op(
    "x86.setzube_m",
    asmfmt = "setzube $addr:m8",
    mcfmt = "EVEX.128.F2.MAP4.W0.ND 46 /0(addr) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct SetzubeM {
    pub flags: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
}
