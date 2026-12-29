use super::*;

/// `rcr`（内存、写死的操作数）
#[mlir::op(
    "x86.rcr_evex_mf",
    asmfmt = "{evex} rcr $addr:m16, <cl> \
        | {evex} rcr $addr:m32, <cl> \
        | {evex} rcr $addr:m64, <cl> \
        | {evex} rcr $addr:m8, <cl>",
    mcfmt = "EVEX.128.66.MAP4.W0 D3 /3(addr) disp8*1 \
        | EVEX.128.MAP4.W0 D3 /3(addr) disp8*1 \
        | EVEX.128.MAP4.W1 D3 /3(addr) disp8*1 \
        | EVEX.128.MAP4.W0 D2 /3(addr) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct RcrEvexMf {
    pub cl: ValueId,
    pub flags: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub msize: u16,
    pub enc: EncVariant,
    #[dtype]
    pub eflags: Eflags,
}
