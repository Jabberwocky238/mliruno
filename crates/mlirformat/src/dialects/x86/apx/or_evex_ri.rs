use super::*;

/// `or`（寄存器、立即数）
#[mlir::op(
    "x86.or_evex_ri",
    asmfmt = "{evex} or $dst:r16, $imm:imm16 \
        | {evex} or $dst:r16, $imm:imm16 \
        | {evex} or $dst:r32, $imm:imm32 \
        | {evex} or $dst:r32, $imm:imm32 \
        | {evex} or $dst:r64, $imm:imm64 \
        | {evex} or $dst:r64, $imm:imm64 \
        | {evex} or $dst:r8, $imm:imm8",
    mcfmt = "EVEX.128.66.MAP4.W0 83 /1({dst, src1}) ib(imm) \
        | EVEX.128.66.MAP4.W0 81 /1({dst, src1}) iw(imm) \
        | EVEX.128.MAP4.W0 83 /1({dst, src1}) ib(imm) \
        | EVEX.128.MAP4.W0 81 /1({dst, src1}) id(imm) \
        | EVEX.128.MAP4.W1 81 /1({dst, src1}) id(imm) \
        | EVEX.128.MAP4.W1 83 /1({dst, src1}) ib(imm) \
        | EVEX.128.MAP4.W0 80 /1({dst, src1}) ib(imm)"
)]
#[derive(PartialEq)]
pub struct OrEvexRi {
    pub src1: ValueId,
    pub imm: i64,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
