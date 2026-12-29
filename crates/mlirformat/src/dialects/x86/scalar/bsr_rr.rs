use super::*;

/// `bsr`（寄存器、寄存器）
#[mlir::op(
    "x86.bsr_rr",
    asmfmt = "bsr $dst:r16, $src2:r16 \
        | bsr $dst:r32, $src2:r32 \
        | bsr $dst:r64, $src2:r64",
    mcfmt = "66 0F BD /r({dst, src1}, src2) o16 \
        | 0F BD /r({dst, src1}, src2) o32 \
        | REX.W 0F BD /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct BsrRr {
    pub src1: ValueId,
    pub src2: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
