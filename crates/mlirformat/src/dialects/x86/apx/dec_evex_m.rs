use super::*;

/// `dec`（内存）
#[mlir::op(
    "x86.dec_evex_m",
    asmfmt = "{evex} dec $addr:m16 \
        | {evex} dec $addr:m32 \
        | {evex} dec $addr:m64 \
        | {evex} dec $addr:m8",
    mcfmt = "EVEX.128.66.MAP4.W0 FF /1(addr) disp8*1 \
        | EVEX.128.MAP4.W0 FF /1(addr) disp8*1 \
        | EVEX.128.MAP4.W1 FF /1(addr) disp8*1 \
        | EVEX.128.MAP4.W0 FE /1(addr) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct DecEvexM {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub msize: u16,
    pub enc: EncVariant,
    #[dtype]
    pub eflags: Eflags,
}
