use super::*;

/// `inc`（寄存器）
#[mlir::op(
    "x86.inc_r",
    asmfmt = "inc $dst:r16 \
        | lock inc $dst:r16 \
        | inc $dst:r16 \
        | inc $dst:r32 \
        | lock inc $dst:r32 \
        | inc $dst:r32 \
        | inc $dst:r64 \
        | lock inc $dst:r64 \
        | inc $dst:r8 \
        | lock inc $dst:r8",
    mcfmt = "66 FF /0({dst, src1}) o16 \
        | F0 66 FF /0({dst, src1}) o16 \
        | 66 40+rd({dst, src1}) o16 N.E. \
        | FF /0({dst, src1}) o32 \
        | F0 FF /0({dst, src1}) o32 \
        | 40+rd({dst, src1}) o32 N.E. \
        | REX.W FF /0({dst, src1}) \
        | F0 REX.W FF /0({dst, src1}) \
        | FE /0({dst, src1}) \
        | F0 FE /0({dst, src1})"
)]
#[derive(PartialEq)]
pub struct IncR {
    pub src1: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
