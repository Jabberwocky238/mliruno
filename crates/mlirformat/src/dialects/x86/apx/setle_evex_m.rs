use super::*;

/// `setle`（内存）
#[mlir::op(
    "x86.setle_evex_m",
    asmfmt = "{evex} setle $addr:m8",
    mcfmt = "EVEX.128.F2.MAP4.W0 4E /0(addr) disp8*16",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct SetleEvexM {
    pub flags: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
}
