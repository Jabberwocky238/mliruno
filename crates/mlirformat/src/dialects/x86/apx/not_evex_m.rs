use super::*;

/// `not`（内存）
#[mlir::op(
    "x86.not_evex_m",
    asmfmt = "{evex} not $addr:m16 \
        | {evex} not $addr:m32 \
        | {evex} not $addr:m64 \
        | {evex} not $addr:m8",
    mcfmt = "EVEX.128.66.MAP4.W0 F7 /2(addr) disp8*1 \
        | EVEX.128.MAP4.W0 F7 /2(addr) disp8*1 \
        | EVEX.128.MAP4.W1 F7 /2(addr) disp8*1 \
        | EVEX.128.MAP4.W0 F6 /2(addr) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct NotEvexM {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub msize: u16,
    pub enc: EncVariant,
}
