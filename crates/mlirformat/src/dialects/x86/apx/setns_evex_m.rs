use super::*;

/// `setns`（内存）
#[mlir::op(
    "x86.setns_evex_m",
    asmfmt = "{evex} setns $addr:m8",
    mcfmt = "EVEX.128.F2.MAP4.W0 49 /0(addr) disp8*16",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct SetnsEvexM {
    pub flags: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
}
