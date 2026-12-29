use super::*;

/// `sar`（内存）
#[mlir::op(
    "x86.sar_evex_m",
    asmfmt = "{evex} sar $addr:m16 \
        | {evex} sar $addr:m32 \
        | {evex} sar $addr:m64 \
        | {evex} sar $addr:m8",
    mcfmt = "EVEX.128.66.MAP4.W0 D1 /7(addr) disp8*1 \
        | EVEX.128.MAP4.W0 D1 /7(addr) disp8*1 \
        | EVEX.128.MAP4.W1 D1 /7(addr) disp8*1 \
        | EVEX.128.MAP4.W0 D0 /7(addr) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct SarEvexM {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub msize: u16,
    pub enc: EncVariant,
    #[dtype]
    pub eflags: Eflags,
}
