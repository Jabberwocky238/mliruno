use super::*;

/// `setzua`（内存）
#[mlir::op(
    "x86.setzua_m",
    asmfmt = "setzua $addr:m8",
    mcfmt = "EVEX.128.F2.MAP4.W0.ND 47 /0(addr) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct SetzuaM {
    pub flags: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
}
