use super::*;

/// `setne`（内存）
#[mlir::op(
    "x86.setne_evex_m",
    asmfmt = "{evex} setne $addr:m8",
    mcfmt = "EVEX.128.F2.MAP4.W0 45 /0(addr) disp8*16",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct SetneEvexM {
    pub flags: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
}
