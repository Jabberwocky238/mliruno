use super::*;

/// `setge`（内存）
#[mlir::op(
    "x86.setge_evex_m",
    asmfmt = "{evex} setge $addr:m8",
    mcfmt = "EVEX.128.F2.MAP4.W0 4D /0(addr) disp8*16",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct SetgeEvexM {
    pub flags: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
}
