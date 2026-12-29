use super::*;

/// `seto`（内存）
#[mlir::op(
    "x86.seto_evex_m",
    asmfmt = "{evex} seto $addr:m8",
    mcfmt = "EVEX.128.F2.MAP4.W0 40 /0(addr) disp8*16",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct SetoEvexM {
    pub flags: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
}
