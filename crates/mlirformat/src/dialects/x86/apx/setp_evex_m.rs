use super::*;

/// `setp`（内存）
#[mlir::op(
    "x86.setp_evex_m",
    asmfmt = "{evex} setp $addr:m8",
    mcfmt = "EVEX.128.F2.MAP4.W0 4A /0(addr) disp8*16",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct SetpEvexM {
    pub flags: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
}
