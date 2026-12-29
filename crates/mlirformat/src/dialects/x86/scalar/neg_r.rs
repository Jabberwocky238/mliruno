use super::*;

/// `neg`（寄存器）
#[mlir::op(
    "x86.neg_r",
    asmfmt = "neg $dst:r16 \
        | lock neg $dst:r16 \
        | neg $dst:r32 \
        | lock neg $dst:r32 \
        | neg $dst:r64 \
        | lock neg $dst:r64 \
        | neg $dst:r8 \
        | lock neg $dst:r8",
    mcfmt = "66 F7 /3({dst, src1}) o16 \
        | F0 66 F7 /3({dst, src1}) o16 \
        | F7 /3({dst, src1}) o32 \
        | F0 F7 /3({dst, src1}) o32 \
        | REX.W F7 /3({dst, src1}) \
        | F0 REX.W F7 /3({dst, src1}) \
        | F6 /3({dst, src1}) \
        | F0 F6 /3({dst, src1})"
)]
#[derive(PartialEq)]
pub struct NegR {
    pub src1: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
