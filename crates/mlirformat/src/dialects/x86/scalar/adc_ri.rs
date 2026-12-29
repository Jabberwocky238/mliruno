use super::*;

/// `adc`（寄存器、立即数）
#[mlir::op(
    "x86.adc_ri",
    asmfmt = "adc $dst:r16, $imm:imm16 \
        | adc $dst:r16, $imm:imm16 \
        | lock adc $dst:r16, $imm:imm16 \
        | adc $dst:r16, $imm:imm16 \
        | lock adc $dst:r16, $imm:imm16 \
        | adc $dst:r32, $imm:imm32 \
        | adc $dst:r32, $imm:imm32 \
        | lock adc $dst:r32, $imm:imm32 \
        | adc $dst:r32, $imm:imm32 \
        | lock adc $dst:r32, $imm:imm32 \
        | adc $dst:r64, $imm:imm64 \
        | adc $dst:r64, $imm:imm64 \
        | lock adc $dst:r64, $imm:imm64 \
        | adc $dst:r64, $imm:imm64 \
        | lock adc $dst:r64, $imm:imm64 \
        | adc $dst:r8, $imm:imm8 \
        | adc $dst:r8, $imm:imm8 \
        | lock adc $dst:r8, $imm:imm8",
    mcfmt = "66 15 iw(imm) o16 acc({dst, src1}) \
        | 66 81 /2({dst, src1}) iw(imm) o16 \
        | F0 66 81 /2({dst, src1}) iw(imm) o16 \
        | 66 83 /2({dst, src1}) ib(imm) o16 \
        | F0 66 83 /2({dst, src1}) ib(imm) o16 \
        | 15 id(imm) o32 acc({dst, src1}) \
        | 81 /2({dst, src1}) id(imm) o32 \
        | F0 81 /2({dst, src1}) id(imm) o32 \
        | 83 /2({dst, src1}) ib(imm) o32 \
        | F0 83 /2({dst, src1}) ib(imm) o32 \
        | REX.W 15 id(imm) acc({dst, src1}) \
        | REX.W 81 /2({dst, src1}) id(imm) \
        | F0 REX.W 81 /2({dst, src1}) id(imm) \
        | REX.W 83 /2({dst, src1}) ib(imm) \
        | F0 REX.W 83 /2({dst, src1}) ib(imm) \
        | 14 ib(imm) acc({dst, src1}) \
        | 80 /2({dst, src1}) ib(imm) \
        | F0 80 /2({dst, src1}) ib(imm)"
)]
#[derive(PartialEq)]
pub struct AdcRi {
    pub src1: ValueId,
    pub flags: ValueId,
    pub imm: i64,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
