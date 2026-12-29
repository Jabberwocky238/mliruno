use super::*;

/// `rol`（内存、写死的操作数）
#[mlir::op(
    "x86.rol_evex_mf",
    asmfmt = "{evex} rol $addr:m16, <cl> \
        | {evex} rol $addr:m32, <cl> \
        | {evex} rol $addr:m64, <cl> \
        | {evex} rol $addr:m8, <cl>",
    mcfmt = "EVEX.128.66.MAP4.W0 D3 /0(addr) disp8*1 \
        | EVEX.128.MAP4.W0 D3 /0(addr) disp8*1 \
        | EVEX.128.MAP4.W1 D3 /0(addr) disp8*1 \
        | EVEX.128.MAP4.W0 D2 /0(addr) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct RolEvexMf {
    pub cl: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub msize: u16,
    pub enc: EncVariant,
    #[dtype]
    pub eflags: Eflags,
}
