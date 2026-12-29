use super::*;

/// `inc`（内存）
#[mlir::op(
    "x86.inc_evex_m",
    asmfmt = "{evex} inc $addr:m16 \
        | {evex} inc $addr:m32 \
        | {evex} inc $addr:m64 \
        | {evex} inc $addr:m8",
    mcfmt = "EVEX.128.66.MAP4.W0 FF /0(addr) disp8*1 \
        | EVEX.128.MAP4.W0 FF /0(addr) disp8*1 \
        | EVEX.128.MAP4.W1 FF /0(addr) disp8*1 \
        | EVEX.128.MAP4.W0 FE /0(addr) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct IncEvexM {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub msize: u16,
    pub enc: EncVariant,
    #[dtype]
    pub eflags: Eflags,
}
