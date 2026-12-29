use super::*;

/// `sub`（内存、立即数）
#[mlir::op(
    "x86.sub_evex_mi",
    asmfmt = "{evex} sub $addr:m16, $imm:imm16 \
        | {evex} sub $addr:m16, $imm:imm16 \
        | {evex} sub $addr:m32, $imm:imm32 \
        | {evex} sub $addr:m32, $imm:imm32 \
        | {evex} sub $addr:m64, $imm:imm64 \
        | {evex} sub $addr:m64, $imm:imm64 \
        | {evex} sub $addr:m8, $imm:imm8",
    mcfmt = "EVEX.128.66.MAP4.W0 83 /5(addr) ib(imm) disp8*1 \
        | EVEX.128.66.MAP4.W0 81 /5(addr) iw(imm) disp8*1 \
        | EVEX.128.MAP4.W0 83 /5(addr) ib(imm) disp8*1 \
        | EVEX.128.MAP4.W0 81 /5(addr) id(imm) disp8*1 \
        | EVEX.128.MAP4.W1 81 /5(addr) id(imm) disp8*1 \
        | EVEX.128.MAP4.W1 83 /5(addr) ib(imm) disp8*1 \
        | EVEX.128.MAP4.W0 80 /5(addr) ib(imm) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct SubEvexMi {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub msize: u16,
    pub imm: i64,
    pub enc: EncVariant,
    #[dtype]
    pub eflags: Eflags,
}
