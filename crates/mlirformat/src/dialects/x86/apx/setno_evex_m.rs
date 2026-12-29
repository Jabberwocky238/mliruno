use super::*;

/// `setno`（内存）
#[mlir::op(
    "x86.setno_evex_m",
    asmfmt = "{evex} setno $addr:m8",
    mcfmt = "EVEX.128.F2.MAP4.W0 41 /0(addr) disp8*16",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct SetnoEvexM {
    pub flags: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
}
