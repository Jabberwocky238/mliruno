use super::*;

/// `setnp`（内存）
#[mlir::op(
    "x86.setnp_evex_m",
    asmfmt = "{evex} setnp $addr:m8",
    mcfmt = "EVEX.128.F2.MAP4.W0 4B /0(addr) disp8*16",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct SetnpEvexM {
    pub flags: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
}
