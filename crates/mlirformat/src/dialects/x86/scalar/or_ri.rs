use super::*;

/// `or`（寄存器、立即数）
#[mlir::op(
    "x86.or_ri",
    asmfmt = "or $dst:r16, $imm:imm16 \
        | or $dst:r16, $imm:imm16 \
        | lock or $dst:r16, $imm:imm16 \
        | or $dst:r16, $imm:imm16 \
        | lock or $dst:r16, $imm:imm16 \
        | or $dst:r32, $imm:imm32 \
        | or $dst:r32, $imm:imm32 \
        | lock or $dst:r32, $imm:imm32 \
        | or $dst:r32, $imm:imm32 \
        | lock or $dst:r32, $imm:imm32 \
        | or $dst:r64, $imm:imm64 \
        | or $dst:r64, $imm:imm64 \
        | lock or $dst:r64, $imm:imm64 \
        | or $dst:r64, $imm:imm64 \
        | lock or $dst:r64, $imm:imm64 \
        | or $dst:r8, $imm:imm8 \
        | or $dst:r8, $imm:imm8 \
        | lock or $dst:r8, $imm:imm8",
    mcfmt = "66 0D iw(imm) o16 acc({dst, src1}) \
        | 66 81 /1({dst, src1}) iw(imm) o16 \
        | F0 66 81 /1({dst, src1}) iw(imm) o16 \
        | 66 83 /1({dst, src1}) ib(imm) o16 \
        | F0 66 83 /1({dst, src1}) ib(imm) o16 \
        | 0D id(imm) o32 acc({dst, src1}) \
        | 81 /1({dst, src1}) id(imm) o32 \
        | F0 81 /1({dst, src1}) id(imm) o32 \
        | 83 /1({dst, src1}) ib(imm) o32 \
        | F0 83 /1({dst, src1}) ib(imm) o32 \
        | REX.W 0D id(imm) acc({dst, src1}) \
        | REX.W 81 /1({dst, src1}) id(imm) \
        | F0 REX.W 81 /1({dst, src1}) id(imm) \
        | REX.W 83 /1({dst, src1}) ib(imm) \
        | F0 REX.W 83 /1({dst, src1}) ib(imm) \
        | 0C ib(imm) acc({dst, src1}) \
        | 80 /1({dst, src1}) ib(imm) \
        | F0 80 /1({dst, src1}) ib(imm)"
)]
#[derive(PartialEq)]
pub struct OrRi {
    pub src1: ValueId,
    pub imm: i64,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
