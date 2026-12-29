use super::*;

/// `sar`（内存、写死的操作数）
#[mlir::op(
    "x86.sar_evex_mf",
    asmfmt = "{evex} sar $addr:m16, <cl> \
        | {evex} sar $addr:m32, <cl> \
        | {evex} sar $addr:m64, <cl> \
        | {evex} sar $addr:m8, <cl>",
    mcfmt = "EVEX.128.66.MAP4.W0 D3 /7(addr) disp8*1 \
        | EVEX.128.MAP4.W0 D3 /7(addr) disp8*1 \
        | EVEX.128.MAP4.W1 D3 /7(addr) disp8*1 \
        | EVEX.128.MAP4.W0 D2 /7(addr) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct SarEvexMf {
    pub cl: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub msize: u16,
    pub enc: EncVariant,
    #[dtype]
    pub eflags: Eflags,
}
