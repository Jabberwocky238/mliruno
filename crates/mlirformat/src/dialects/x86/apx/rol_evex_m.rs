use super::*;

/// `rol`（内存）
#[mlir::op(
    "x86.rol_evex_m",
    asmfmt = "{evex} rol $addr:m16 \
        | {evex} rol $addr:m32 \
        | {evex} rol $addr:m64 \
        | {evex} rol $addr:m8",
    mcfmt = "EVEX.128.66.MAP4.W0 D1 /0(addr) disp8*1 \
        | EVEX.128.MAP4.W0 D1 /0(addr) disp8*1 \
        | EVEX.128.MAP4.W1 D1 /0(addr) disp8*1 \
        | EVEX.128.MAP4.W0 D0 /0(addr) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct RolEvexM {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub msize: u16,
    pub enc: EncVariant,
    #[dtype]
    pub eflags: Eflags,
}
