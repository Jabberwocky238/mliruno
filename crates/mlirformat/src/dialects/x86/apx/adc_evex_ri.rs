use super::*;

/// `adc`（寄存器、立即数）
#[mlir::op(
    "x86.adc_evex_ri",
    asmfmt = "{evex} adc $dst:r16, $imm:imm16 \
        | {evex} adc $dst:r16, $imm:imm16 \
        | {evex} adc $dst:r32, $imm:imm32 \
        | {evex} adc $dst:r32, $imm:imm32 \
        | {evex} adc $dst:r64, $imm:imm64 \
        | {evex} adc $dst:r64, $imm:imm64 \
        | {evex} adc $dst:r8, $imm:imm8",
    mcfmt = "EVEX.128.66.MAP4.W0 83 /2({dst, src1}) ib(imm) \
        | EVEX.128.66.MAP4.W0 81 /2({dst, src1}) iw(imm) \
        | EVEX.128.MAP4.W0 83 /2({dst, src1}) ib(imm) \
        | EVEX.128.MAP4.W0 81 /2({dst, src1}) id(imm) \
        | EVEX.128.MAP4.W1 81 /2({dst, src1}) id(imm) \
        | EVEX.128.MAP4.W1 83 /2({dst, src1}) ib(imm) \
        | EVEX.128.MAP4.W0 80 /2({dst, src1}) ib(imm)"
)]
#[derive(PartialEq)]
pub struct AdcEvexRi {
    pub src1: ValueId,
    pub flags: ValueId,
    pub imm: i64,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
