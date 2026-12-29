use super::*;

/// `sete`（内存）
#[mlir::op(
    "x86.sete_evex_m",
    asmfmt = "{evex} sete $addr:m8",
    mcfmt = "EVEX.128.F2.MAP4.W0 44 /0(addr) disp8*16",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct SeteEvexM {
    pub flags: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
}
