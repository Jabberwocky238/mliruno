use super::*;

/// `bsf`（寄存器、寄存器）
#[mlir::op(
    "x86.bsf_rr",
    asmfmt = "bsf $dst:r16, $src2:r16 \
        | bsf $dst:r32, $src2:r32 \
        | bsf $dst:r64, $src2:r64",
    mcfmt = "66 0F BC /r({dst, src1}, src2) o16 \
        | 0F BC /r({dst, src1}, src2) o32 \
        | REX.W 0F BC /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct BsfRr {
    pub src1: ValueId,
    pub src2: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
