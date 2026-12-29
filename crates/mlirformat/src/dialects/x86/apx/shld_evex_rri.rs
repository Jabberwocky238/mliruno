use super::*;

/// `shld`（寄存器、寄存器、立即数）
#[mlir::op(
    "x86.shld_evex_rri",
    asmfmt = "{evex} shld $dst:r16, $src2:r16, $imm:imm8 \
        | {evex} shld $dst:r32, $src2:r32, $imm:imm8 \
        | {evex} shld $dst:r64, $src2:r64, $imm:imm8",
    mcfmt = "EVEX.128.66.MAP4.W0 24 /r(src2, {dst, src1}) ib(imm) \
        | EVEX.128.MAP4.W0 24 /r(src2, {dst, src1}) ib(imm) \
        | EVEX.128.MAP4.W1 24 /r(src2, {dst, src1}) ib(imm)"
)]
#[derive(PartialEq)]
pub struct ShldEvexRri {
    pub src1: ValueId,
    pub src2: ValueId,
    pub imm: i64,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
