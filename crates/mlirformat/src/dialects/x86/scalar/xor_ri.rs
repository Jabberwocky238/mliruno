use super::*;

/// `xor`（寄存器、立即数）
#[mlir::op(
    "x86.xor_ri",
    asmfmt = "xor $dst:r16, $imm:imm16 \
        | xor $dst:r16, $imm:imm16 \
        | lock xor $dst:r16, $imm:imm16 \
        | xor $dst:r16, $imm:imm16 \
        | lock xor $dst:r16, $imm:imm16 \
        | xor $dst:r32, $imm:imm32 \
        | xor $dst:r32, $imm:imm32 \
        | lock xor $dst:r32, $imm:imm32 \
        | xor $dst:r32, $imm:imm32 \
        | lock xor $dst:r32, $imm:imm32 \
        | xor $dst:r64, $imm:imm64 \
        | xor $dst:r64, $imm:imm64 \
        | lock xor $dst:r64, $imm:imm64 \
        | xor $dst:r64, $imm:imm64 \
        | lock xor $dst:r64, $imm:imm64 \
        | xor $dst:r8, $imm:imm8 \
        | xor $dst:r8, $imm:imm8 \
        | lock xor $dst:r8, $imm:imm8",
    mcfmt = "66 35 iw(imm) o16 acc({dst, src1}) \
        | 66 81 /6({dst, src1}) iw(imm) o16 \
        | F0 66 81 /6({dst, src1}) iw(imm) o16 \
        | 66 83 /6({dst, src1}) ib(imm) o16 \
        | F0 66 83 /6({dst, src1}) ib(imm) o16 \
        | 35 id(imm) o32 acc({dst, src1}) \
        | 81 /6({dst, src1}) id(imm) o32 \
        | F0 81 /6({dst, src1}) id(imm) o32 \
        | 83 /6({dst, src1}) ib(imm) o32 \
        | F0 83 /6({dst, src1}) ib(imm) o32 \
        | REX.W 35 id(imm) acc({dst, src1}) \
        | REX.W 81 /6({dst, src1}) id(imm) \
        | F0 REX.W 81 /6({dst, src1}) id(imm) \
        | REX.W 83 /6({dst, src1}) ib(imm) \
        | F0 REX.W 83 /6({dst, src1}) ib(imm) \
        | 34 ib(imm) acc({dst, src1}) \
        | 80 /6({dst, src1}) ib(imm) \
        | F0 80 /6({dst, src1}) ib(imm)"
)]
#[derive(PartialEq)]
pub struct XorRi {
    pub src1: ValueId,
    pub imm: i64,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
