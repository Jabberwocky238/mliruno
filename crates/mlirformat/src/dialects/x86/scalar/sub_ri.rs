use super::*;

/// `sub`（寄存器、立即数）
#[mlir::op(
    "x86.sub_ri",
    asmfmt = "sub $dst:r16, $imm:imm16 \
        | sub $dst:r16, $imm:imm16 \
        | lock sub $dst:r16, $imm:imm16 \
        | sub $dst:r16, $imm:imm16 \
        | lock sub $dst:r16, $imm:imm16 \
        | sub $dst:r32, $imm:imm32 \
        | sub $dst:r32, $imm:imm32 \
        | lock sub $dst:r32, $imm:imm32 \
        | sub $dst:r32, $imm:imm32 \
        | lock sub $dst:r32, $imm:imm32 \
        | sub $dst:r64, $imm:imm64 \
        | sub $dst:r64, $imm:imm64 \
        | lock sub $dst:r64, $imm:imm64 \
        | sub $dst:r64, $imm:imm64 \
        | lock sub $dst:r64, $imm:imm64 \
        | sub $dst:r8, $imm:imm8 \
        | sub $dst:r8, $imm:imm8 \
        | lock sub $dst:r8, $imm:imm8",
    mcfmt = "66 2D iw(imm) o16 acc({dst, src1}) \
        | 66 81 /5({dst, src1}) iw(imm) o16 \
        | F0 66 81 /5({dst, src1}) iw(imm) o16 \
        | 66 83 /5({dst, src1}) ib(imm) o16 \
        | F0 66 83 /5({dst, src1}) ib(imm) o16 \
        | 2D id(imm) o32 acc({dst, src1}) \
        | 81 /5({dst, src1}) id(imm) o32 \
        | F0 81 /5({dst, src1}) id(imm) o32 \
        | 83 /5({dst, src1}) ib(imm) o32 \
        | F0 83 /5({dst, src1}) ib(imm) o32 \
        | REX.W 2D id(imm) acc({dst, src1}) \
        | REX.W 81 /5({dst, src1}) id(imm) \
        | F0 REX.W 81 /5({dst, src1}) id(imm) \
        | REX.W 83 /5({dst, src1}) ib(imm) \
        | F0 REX.W 83 /5({dst, src1}) ib(imm) \
        | 2C ib(imm) acc({dst, src1}) \
        | 80 /5({dst, src1}) ib(imm) \
        | F0 80 /5({dst, src1}) ib(imm)"
)]
#[derive(PartialEq)]
pub struct SubRi {
    pub src1: ValueId,
    pub imm: i64,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
