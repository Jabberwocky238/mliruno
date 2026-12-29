use super::*;

/// `rcr`（内存）
#[mlir::op(
    "x86.rcr_evex_m",
    asmfmt = "{evex} rcr $addr:m16 \
        | {evex} rcr $addr:m32 \
        | {evex} rcr $addr:m64 \
        | {evex} rcr $addr:m8",
    mcfmt = "EVEX.128.66.MAP4.W0 D1 /3(addr) disp8*1 \
        | EVEX.128.MAP4.W0 D1 /3(addr) disp8*1 \
        | EVEX.128.MAP4.W1 D1 /3(addr) disp8*1 \
        | EVEX.128.MAP4.W0 D0 /3(addr) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct RcrEvexM {
    pub flags: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub msize: u16,
    pub enc: EncVariant,
    #[dtype]
    pub eflags: Eflags,
}
