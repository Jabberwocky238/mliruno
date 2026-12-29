use super::*;

/// `inc`（寄存器）
#[mlir::op(
    "x86.inc_evex_r",
    asmfmt = "{evex} inc $dst:r16 \
        | {evex} inc $dst:r32 \
        | {evex} inc $dst:r64 \
        | {evex} inc $dst:r8",
    mcfmt = "EVEX.128.66.MAP4.W0 FF /0({dst, src1}) \
        | EVEX.128.MAP4.W0 FF /0({dst, src1}) \
        | EVEX.128.MAP4.W1 FF /0({dst, src1}) \
        | EVEX.128.MAP4.W0 FE /0({dst, src1})"
)]
#[derive(PartialEq)]
pub struct IncEvexR {
    pub src1: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
