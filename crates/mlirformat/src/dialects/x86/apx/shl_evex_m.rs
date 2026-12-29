use super::*;

/// `shl`（内存）
#[mlir::op(
    "x86.shl_evex_m",
    asmfmt = "{evex} shl $addr:m16 \
        | {evex} shl $addr:m32 \
        | {evex} shl $addr:m64 \
        | {evex} shl $addr:m8",
    mcfmt = "EVEX.128.66.MAP4.W0 D1 /4(addr) disp8*1 \
        | EVEX.128.MAP4.W0 D1 /4(addr) disp8*1 \
        | EVEX.128.MAP4.W1 D1 /4(addr) disp8*1 \
        | EVEX.128.MAP4.W0 D0 /4(addr) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct ShlEvexM {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub msize: u16,
    pub enc: EncVariant,
    #[dtype]
    pub eflags: Eflags,
}
