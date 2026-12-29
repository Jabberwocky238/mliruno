use super::*;

/// `rcl`（寄存器、立即数）
#[mlir::op(
    "x86.rcl_evex_ri",
    asmfmt = "{evex} rcl $dst:r16, $imm:imm8 \
        | {evex} rcl $dst:r32, $imm:imm8 \
        | {evex} rcl $dst:r64, $imm:imm8 \
        | {evex} rcl $dst:r8, $imm:imm8",
    mcfmt = "EVEX.128.66.MAP4.W0 C1 /2({dst, src1}) ib(imm) \
        | EVEX.128.MAP4.W0 C1 /2({dst, src1}) ib(imm) \
        | EVEX.128.MAP4.W1 C1 /2({dst, src1}) ib(imm) \
        | EVEX.128.MAP4.W0 C0 /2({dst, src1}) ib(imm)"
)]
#[derive(PartialEq)]
pub struct RclEvexRi {
    pub src1: ValueId,
    pub flags: ValueId,
    pub imm: i64,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
