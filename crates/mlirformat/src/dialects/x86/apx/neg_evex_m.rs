use super::*;

/// `neg`（内存）
#[mlir::op(
    "x86.neg_evex_m",
    asmfmt = "{evex} neg $addr:m16 \
        | {evex} neg $addr:m32 \
        | {evex} neg $addr:m64 \
        | {evex} neg $addr:m8",
    mcfmt = "EVEX.128.66.MAP4.W0 F7 /3(addr) disp8*1 \
        | EVEX.128.MAP4.W0 F7 /3(addr) disp8*1 \
        | EVEX.128.MAP4.W1 F7 /3(addr) disp8*1 \
        | EVEX.128.MAP4.W0 F6 /3(addr) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct NegEvexM {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub msize: u16,
    pub enc: EncVariant,
    #[dtype]
    pub eflags: Eflags,
}
