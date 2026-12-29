use super::*;

/// `seta`（内存）
#[mlir::op(
    "x86.seta_evex_m",
    asmfmt = "{evex} seta $addr:m8",
    mcfmt = "EVEX.128.F2.MAP4.W0 47 /0(addr) disp8*16",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct SetaEvexM {
    pub flags: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
}
