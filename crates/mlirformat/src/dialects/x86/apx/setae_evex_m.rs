use super::*;

/// `setae`（内存）
#[mlir::op(
    "x86.setae_evex_m",
    asmfmt = "{evex} setae $addr:m8",
    mcfmt = "EVEX.128.F2.MAP4.W0 43 /0(addr) disp8*16",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct SetaeEvexM {
    pub flags: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
}
