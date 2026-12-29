use super::*;

/// `neg`（寄存器）
#[mlir::op(
    "x86.neg_evex_r",
    asmfmt = "{evex} neg $dst:r16 \
        | {evex} neg $dst:r32 \
        | {evex} neg $dst:r64 \
        | {evex} neg $dst:r8",
    mcfmt = "EVEX.128.66.MAP4.W0 F7 /3({dst, src1}) \
        | EVEX.128.MAP4.W0 F7 /3({dst, src1}) \
        | EVEX.128.MAP4.W1 F7 /3({dst, src1}) \
        | EVEX.128.MAP4.W0 F6 /3({dst, src1})"
)]
#[derive(PartialEq)]
pub struct NegEvexR {
    pub src1: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
