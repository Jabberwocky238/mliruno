use super::*;

/// `setg`（内存）
#[mlir::op(
    "x86.setg_evex_m",
    asmfmt = "{evex} setg $addr:m8",
    mcfmt = "EVEX.128.F2.MAP4.W0 4F /0(addr) disp8*16",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct SetgEvexM {
    pub flags: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
}
