use super::*;

/// `sbb`（寄存器、立即数）
#[mlir::op(
    "x86.sbb_evex_ri",
    asmfmt = "{evex} sbb $dst:r16, $imm:imm16 \
        | {evex} sbb $dst:r16, $imm:imm16 \
        | {evex} sbb $dst:r32, $imm:imm32 \
        | {evex} sbb $dst:r32, $imm:imm32 \
        | {evex} sbb $dst:r64, $imm:imm64 \
        | {evex} sbb $dst:r64, $imm:imm64 \
        | {evex} sbb $dst:r8, $imm:imm8",
    mcfmt = "EVEX.128.66.MAP4.W0 83 /3({dst, src1}) ib(imm) \
        | EVEX.128.66.MAP4.W0 81 /3({dst, src1}) iw(imm) \
        | EVEX.128.MAP4.W0 83 /3({dst, src1}) ib(imm) \
        | EVEX.128.MAP4.W0 81 /3({dst, src1}) id(imm) \
        | EVEX.128.MAP4.W1 81 /3({dst, src1}) id(imm) \
        | EVEX.128.MAP4.W1 83 /3({dst, src1}) ib(imm) \
        | EVEX.128.MAP4.W0 80 /3({dst, src1}) ib(imm)"
)]
#[derive(PartialEq)]
pub struct SbbEvexRi {
    pub src1: ValueId,
    pub flags: ValueId,
    pub imm: i64,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
