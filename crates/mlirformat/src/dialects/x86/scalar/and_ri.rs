use super::*;

/// `and`（寄存器、立即数）
#[mlir::op(
    "x86.and_ri",
    asmfmt = "and $dst:r16, $imm:imm16 \
        | and $dst:r16, $imm:imm16 \
        | lock and $dst:r16, $imm:imm16 \
        | and $dst:r16, $imm:imm16 \
        | lock and $dst:r16, $imm:imm16 \
        | and $dst:r32, $imm:imm32 \
        | and $dst:r32, $imm:imm32 \
        | lock and $dst:r32, $imm:imm32 \
        | and $dst:r32, $imm:imm32 \
        | lock and $dst:r32, $imm:imm32 \
        | and $dst:r64, $imm:imm64 \
        | and $dst:r64, $imm:imm64 \
        | lock and $dst:r64, $imm:imm64 \
        | and $dst:r64, $imm:imm64 \
        | lock and $dst:r64, $imm:imm64 \
        | and $dst:r8, $imm:imm8 \
        | and $dst:r8, $imm:imm8 \
        | lock and $dst:r8, $imm:imm8",
    mcfmt = "66 25 iw(imm) o16 acc({dst, src1}) \
        | 66 81 /4({dst, src1}) iw(imm) o16 \
        | F0 66 81 /4({dst, src1}) iw(imm) o16 \
        | 66 83 /4({dst, src1}) ib(imm) o16 \
        | F0 66 83 /4({dst, src1}) ib(imm) o16 \
        | 25 id(imm) o32 acc({dst, src1}) \
        | 81 /4({dst, src1}) id(imm) o32 \
        | F0 81 /4({dst, src1}) id(imm) o32 \
        | 83 /4({dst, src1}) ib(imm) o32 \
        | F0 83 /4({dst, src1}) ib(imm) o32 \
        | REX.W 25 id(imm) acc({dst, src1}) \
        | REX.W 81 /4({dst, src1}) id(imm) \
        | F0 REX.W 81 /4({dst, src1}) id(imm) \
        | REX.W 83 /4({dst, src1}) ib(imm) \
        | F0 REX.W 83 /4({dst, src1}) ib(imm) \
        | 24 ib(imm) acc({dst, src1}) \
        | 80 /4({dst, src1}) ib(imm) \
        | F0 80 /4({dst, src1}) ib(imm)"
)]
#[derive(PartialEq)]
pub struct AndRi {
    pub src1: ValueId,
    pub imm: i64,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
