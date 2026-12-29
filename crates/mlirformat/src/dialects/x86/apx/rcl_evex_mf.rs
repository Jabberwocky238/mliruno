use super::*;

/// `rcl`（内存、写死的操作数）
#[mlir::op(
    "x86.rcl_evex_mf",
    asmfmt = "{evex} rcl $addr:m16, <cl> \
        | {evex} rcl $addr:m32, <cl> \
        | {evex} rcl $addr:m64, <cl> \
        | {evex} rcl $addr:m8, <cl>",
    mcfmt = "EVEX.128.66.MAP4.W0 D3 /2(addr) disp8*1 \
        | EVEX.128.MAP4.W0 D3 /2(addr) disp8*1 \
        | EVEX.128.MAP4.W1 D3 /2(addr) disp8*1 \
        | EVEX.128.MAP4.W0 D2 /2(addr) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct RclEvexMf {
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
