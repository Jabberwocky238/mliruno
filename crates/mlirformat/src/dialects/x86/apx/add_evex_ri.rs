use super::*;

/// `add`（寄存器、立即数）
#[mlir::op(
    "x86.add_evex_ri",
    asmfmt = "{evex} add $dst:r16, $imm:imm16 \
        | {evex} add $dst:r16, $imm:imm16 \
        | {evex} add $dst:r32, $imm:imm32 \
        | {evex} add $dst:r32, $imm:imm32 \
        | {evex} add $dst:r64, $imm:imm64 \
        | {evex} add $dst:r64, $imm:imm64 \
        | {evex} add $dst:r8, $imm:imm8",
    mcfmt = "EVEX.128.66.MAP4.W0 83 /0({dst, src1}) ib(imm) \
        | EVEX.128.66.MAP4.W0 81 /0({dst, src1}) iw(imm) \
        | EVEX.128.MAP4.W0 83 /0({dst, src1}) ib(imm) \
        | EVEX.128.MAP4.W0 81 /0({dst, src1}) id(imm) \
        | EVEX.128.MAP4.W1 81 /0({dst, src1}) id(imm) \
        | EVEX.128.MAP4.W1 83 /0({dst, src1}) ib(imm) \
        | EVEX.128.MAP4.W0 80 /0({dst, src1}) ib(imm)"
)]
#[derive(PartialEq)]
pub struct AddEvexRi {
    pub src1: ValueId,
    pub imm: i64,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
