use super::*;

/// `ror`（寄存器、立即数）
#[mlir::op(
    "x86.ror_evex_ri",
    asmfmt = "{evex} ror $dst:r16, $imm:imm8 \
        | {evex} ror $dst:r32, $imm:imm8 \
        | {evex} ror $dst:r64, $imm:imm8 \
        | {evex} ror $dst:r8, $imm:imm8",
    mcfmt = "EVEX.128.66.MAP4.W0 C1 /1({dst, src1}) ib(imm) \
        | EVEX.128.MAP4.W0 C1 /1({dst, src1}) ib(imm) \
        | EVEX.128.MAP4.W1 C1 /1({dst, src1}) ib(imm) \
        | EVEX.128.MAP4.W0 C0 /1({dst, src1}) ib(imm)"
)]
#[derive(PartialEq)]
pub struct RorEvexRi {
    pub src1: ValueId,
    pub imm: i64,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
