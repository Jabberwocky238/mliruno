use super::*;

/// `shr`（内存）
#[mlir::op(
    "x86.shr_evex_m",
    asmfmt = "{evex} shr $addr:m16 \
        | {evex} shr $addr:m32 \
        | {evex} shr $addr:m64 \
        | {evex} shr $addr:m8",
    mcfmt = "EVEX.128.66.MAP4.W0 D1 /5(addr) disp8*1 \
        | EVEX.128.MAP4.W0 D1 /5(addr) disp8*1 \
        | EVEX.128.MAP4.W1 D1 /5(addr) disp8*1 \
        | EVEX.128.MAP4.W0 D0 /5(addr) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct ShrEvexM {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub msize: u16,
    pub enc: EncVariant,
    #[dtype]
    pub eflags: Eflags,
}
