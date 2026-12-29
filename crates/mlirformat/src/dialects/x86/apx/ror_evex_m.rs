use super::*;

/// `ror`（内存）
#[mlir::op(
    "x86.ror_evex_m",
    asmfmt = "{evex} ror $addr:m16 \
        | {evex} ror $addr:m32 \
        | {evex} ror $addr:m64 \
        | {evex} ror $addr:m8",
    mcfmt = "EVEX.128.66.MAP4.W0 D1 /1(addr) disp8*1 \
        | EVEX.128.MAP4.W0 D1 /1(addr) disp8*1 \
        | EVEX.128.MAP4.W1 D1 /1(addr) disp8*1 \
        | EVEX.128.MAP4.W0 D0 /1(addr) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct RorEvexM {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub msize: u16,
    pub enc: EncVariant,
    #[dtype]
    pub eflags: Eflags,
}
