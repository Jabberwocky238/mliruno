use super::*;

/// `xor`（寄存器、立即数）
#[mlir::op(
    "x86.xor_evex_ri",
    asmfmt = "{evex} xor $dst:r16, $imm:imm16 \
        | {evex} xor $dst:r16, $imm:imm16 \
        | {evex} xor $dst:r32, $imm:imm32 \
        | {evex} xor $dst:r32, $imm:imm32 \
        | {evex} xor $dst:r64, $imm:imm64 \
        | {evex} xor $dst:r64, $imm:imm64 \
        | {evex} xor $dst:r8, $imm:imm8",
    mcfmt = "EVEX.128.66.MAP4.W0 83 /6({dst, src1}) ib(imm) \
        | EVEX.128.66.MAP4.W0 81 /6({dst, src1}) iw(imm) \
        | EVEX.128.MAP4.W0 83 /6({dst, src1}) ib(imm) \
        | EVEX.128.MAP4.W0 81 /6({dst, src1}) id(imm) \
        | EVEX.128.MAP4.W1 81 /6({dst, src1}) id(imm) \
        | EVEX.128.MAP4.W1 83 /6({dst, src1}) ib(imm) \
        | EVEX.128.MAP4.W0 80 /6({dst, src1}) ib(imm)"
)]
#[derive(PartialEq)]
pub struct XorEvexRi {
    pub src1: ValueId,
    pub imm: i64,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
