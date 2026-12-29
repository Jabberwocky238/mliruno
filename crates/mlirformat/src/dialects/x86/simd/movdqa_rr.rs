use super::*;

/// `movdqa`（寄存器、寄存器）
#[mlir::op(
    "x86.movdqa_rr",
    asmfmt = "movdqa $dst:xmm1, $src1:xmm2 \
        | movdqa $dst:xmm1, $src1:xmm2",
    mcfmt = "66 0F 6F /r(dst, src1) \
        | 66 0F 7F /r(src1, dst)"
)]
#[derive(PartialEq)]
pub struct MovdqaRr {
    pub src1: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
