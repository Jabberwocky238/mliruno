use super::*;

/// `add`（寄存器、立即数）
#[mlir::op(
    "x86.add_ri",
    asmfmt = "add $dst:r16, $imm:imm16 \
        | add $dst:r16, $imm:imm16 \
        | lock add $dst:r16, $imm:imm16 \
        | add $dst:r16, $imm:imm16 \
        | lock add $dst:r16, $imm:imm16 \
        | add $dst:r32, $imm:imm32 \
        | add $dst:r32, $imm:imm32 \
        | lock add $dst:r32, $imm:imm32 \
        | add $dst:r32, $imm:imm32 \
        | lock add $dst:r32, $imm:imm32 \
        | add $dst:r64, $imm:imm64 \
        | add $dst:r64, $imm:imm64 \
        | lock add $dst:r64, $imm:imm64 \
        | add $dst:r64, $imm:imm64 \
        | lock add $dst:r64, $imm:imm64 \
        | add $dst:r8, $imm:imm8 \
        | add $dst:r8, $imm:imm8 \
        | lock add $dst:r8, $imm:imm8",
    mcfmt = "66 05 iw(imm) o16 acc({dst, src1}) \
        | 66 81 /0({dst, src1}) iw(imm) o16 \
        | F0 66 81 /0({dst, src1}) iw(imm) o16 \
        | 66 83 /0({dst, src1}) ib(imm) o16 \
        | F0 66 83 /0({dst, src1}) ib(imm) o16 \
        | 05 id(imm) o32 acc({dst, src1}) \
        | 81 /0({dst, src1}) id(imm) o32 \
        | F0 81 /0({dst, src1}) id(imm) o32 \
        | 83 /0({dst, src1}) ib(imm) o32 \
        | F0 83 /0({dst, src1}) ib(imm) o32 \
        | REX.W 05 id(imm) acc({dst, src1}) \
        | REX.W 81 /0({dst, src1}) id(imm) \
        | F0 REX.W 81 /0({dst, src1}) id(imm) \
        | REX.W 83 /0({dst, src1}) ib(imm) \
        | F0 REX.W 83 /0({dst, src1}) ib(imm) \
        | 04 ib(imm) acc({dst, src1}) \
        | 80 /0({dst, src1}) ib(imm) \
        | F0 80 /0({dst, src1}) ib(imm)"
)]
#[derive(PartialEq)]
pub struct AddRi {
    pub src1: ValueId,
    pub imm: i64,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
