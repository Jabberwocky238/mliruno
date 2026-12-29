use super::*;

/// `setl`（内存）
#[mlir::op(
    "x86.setl_evex_m",
    asmfmt = "{evex} setl $addr:m8",
    mcfmt = "EVEX.128.F2.MAP4.W0 4C /0(addr) disp8*16",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct SetlEvexM {
    pub flags: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
}
