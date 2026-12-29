use super::*;

/// `rcr`（寄存器）
#[mlir::op(
    "x86.rcr_evex_r",
    asmfmt = "{evex} rcr $dst:r16 \
        | {evex} rcr $dst:r32 \
        | {evex} rcr $dst:r64 \
        | {evex} rcr $dst:r8",
    mcfmt = "EVEX.128.66.MAP4.W0 D1 /3({dst, src1}) \
        | EVEX.128.MAP4.W0 D1 /3({dst, src1}) \
        | EVEX.128.MAP4.W1 D1 /3({dst, src1}) \
        | EVEX.128.MAP4.W0 D0 /3({dst, src1})"
)]
#[derive(PartialEq)]
pub struct RcrEvexR {
    pub src1: ValueId,
    pub flags: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
