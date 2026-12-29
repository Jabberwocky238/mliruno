use super::*;

/// `and`（寄存器、立即数）
#[mlir::op(
    "x86.and_evex_ri",
    asmfmt = "{evex} and $dst:r16, $imm:imm16 \
        | {evex} and $dst:r16, $imm:imm16 \
        | {evex} and $dst:r32, $imm:imm32 \
        | {evex} and $dst:r32, $imm:imm32 \
        | {evex} and $dst:r64, $imm:imm64 \
        | {evex} and $dst:r64, $imm:imm64 \
        | {evex} and $dst:r8, $imm:imm8",
    mcfmt = "EVEX.128.66.MAP4.W0 83 /4({dst, src1}) ib(imm) \
        | EVEX.128.66.MAP4.W0 81 /4({dst, src1}) iw(imm) \
        | EVEX.128.MAP4.W0 83 /4({dst, src1}) ib(imm) \
        | EVEX.128.MAP4.W0 81 /4({dst, src1}) id(imm) \
        | EVEX.128.MAP4.W1 81 /4({dst, src1}) id(imm) \
        | EVEX.128.MAP4.W1 83 /4({dst, src1}) ib(imm) \
        | EVEX.128.MAP4.W0 80 /4({dst, src1}) ib(imm)"
)]
#[derive(PartialEq)]
pub struct AndEvexRi {
    pub src1: ValueId,
    pub imm: i64,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
