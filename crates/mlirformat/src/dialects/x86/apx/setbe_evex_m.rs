use super::*;

/// `setbe`（内存）
#[mlir::op(
    "x86.setbe_evex_m",
    asmfmt = "{evex} setbe $addr:m8",
    mcfmt = "EVEX.128.F2.MAP4.W0 46 /0(addr) disp8*16",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct SetbeEvexM {
    pub flags: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
}
