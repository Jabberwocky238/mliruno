use super::*;

/// `adc`（内存、立即数）
#[mlir::op(
    "x86.adc_evex_mi",
    asmfmt = "{evex} adc $addr:m16, $imm:imm16 \
        | {evex} adc $addr:m16, $imm:imm16 \
        | {evex} adc $addr:m32, $imm:imm32 \
        | {evex} adc $addr:m32, $imm:imm32 \
        | {evex} adc $addr:m64, $imm:imm64 \
        | {evex} adc $addr:m64, $imm:imm64 \
        | {evex} adc $addr:m8, $imm:imm8",
    mcfmt = "EVEX.128.66.MAP4.W0 83 /2(addr) ib(imm) disp8*1 \
        | EVEX.128.66.MAP4.W0 81 /2(addr) iw(imm) disp8*1 \
        | EVEX.128.MAP4.W0 83 /2(addr) ib(imm) disp8*1 \
        | EVEX.128.MAP4.W0 81 /2(addr) id(imm) disp8*1 \
        | EVEX.128.MAP4.W1 81 /2(addr) id(imm) disp8*1 \
        | EVEX.128.MAP4.W1 83 /2(addr) ib(imm) disp8*1 \
        | EVEX.128.MAP4.W0 80 /2(addr) ib(imm) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct AdcEvexMi {
    pub flags: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub msize: u16,
    pub imm: i64,
    pub enc: EncVariant,
    #[dtype]
    pub eflags: Eflags,
}
