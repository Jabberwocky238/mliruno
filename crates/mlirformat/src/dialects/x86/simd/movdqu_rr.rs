use super::*;

/// `movdqu`（寄存器、寄存器）
#[mlir::op(
    "x86.movdqu_rr",
    asmfmt = "movdqu $dst:xmm1, $src1:xmm2 \
        | movdqu $dst:xmm1, $src1:xmm2",
    mcfmt = "F3 0F 6F /r(dst, src1) \
        | F3 0F 7F /r(src1, dst)"
)]
#[derive(PartialEq)]
pub struct MovdquRr {
    pub src1: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
