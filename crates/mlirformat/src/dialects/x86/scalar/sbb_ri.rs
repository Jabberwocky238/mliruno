use super::*;

/// `sbb`（寄存器、立即数）
#[mlir::op(
    "x86.sbb_ri",
    asmfmt = "sbb $dst:r16, $imm:imm16 \
        | sbb $dst:r16, $imm:imm16 \
        | lock sbb $dst:r16, $imm:imm16 \
        | sbb $dst:r16, $imm:imm16 \
        | lock sbb $dst:r16, $imm:imm16 \
        | sbb $dst:r32, $imm:imm32 \
        | sbb $dst:r32, $imm:imm32 \
        | lock sbb $dst:r32, $imm:imm32 \
        | sbb $dst:r32, $imm:imm32 \
        | lock sbb $dst:r32, $imm:imm32 \
        | sbb $dst:r64, $imm:imm64 \
        | sbb $dst:r64, $imm:imm64 \
        | lock sbb $dst:r64, $imm:imm64 \
        | sbb $dst:r64, $imm:imm64 \
        | lock sbb $dst:r64, $imm:imm64 \
        | sbb $dst:r8, $imm:imm8 \
        | sbb $dst:r8, $imm:imm8 \
        | lock sbb $dst:r8, $imm:imm8",
    mcfmt = "66 1D iw(imm) o16 acc({dst, src1}) \
        | 66 81 /3({dst, src1}) iw(imm) o16 \
        | F0 66 81 /3({dst, src1}) iw(imm) o16 \
        | 66 83 /3({dst, src1}) ib(imm) o16 \
        | F0 66 83 /3({dst, src1}) ib(imm) o16 \
        | 1D id(imm) o32 acc({dst, src1}) \
        | 81 /3({dst, src1}) id(imm) o32 \
        | F0 81 /3({dst, src1}) id(imm) o32 \
        | 83 /3({dst, src1}) ib(imm) o32 \
        | F0 83 /3({dst, src1}) ib(imm) o32 \
        | REX.W 1D id(imm) acc({dst, src1}) \
        | REX.W 81 /3({dst, src1}) id(imm) \
        | F0 REX.W 81 /3({dst, src1}) id(imm) \
        | REX.W 83 /3({dst, src1}) ib(imm) \
        | F0 REX.W 83 /3({dst, src1}) ib(imm) \
        | 1C ib(imm) acc({dst, src1}) \
        | 80 /3({dst, src1}) ib(imm) \
        | F0 80 /3({dst, src1}) ib(imm)"
)]
#[derive(PartialEq)]
pub struct SbbRi {
    pub src1: ValueId,
    pub flags: ValueId,
    pub imm: i64,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
