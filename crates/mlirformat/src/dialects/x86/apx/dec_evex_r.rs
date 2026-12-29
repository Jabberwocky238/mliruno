use super::*;

/// `dec`（寄存器）
#[mlir::op(
    "x86.dec_evex_r",
    asmfmt = "{evex} dec $dst:r16 \
        | {evex} dec $dst:r32 \
        | {evex} dec $dst:r64 \
        | {evex} dec $dst:r8",
    mcfmt = "EVEX.128.66.MAP4.W0 FF /1({dst, src1}) \
        | EVEX.128.MAP4.W0 FF /1({dst, src1}) \
        | EVEX.128.MAP4.W1 FF /1({dst, src1}) \
        | EVEX.128.MAP4.W0 FE /1({dst, src1})"
)]
#[derive(PartialEq)]
pub struct DecEvexR {
    pub src1: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
