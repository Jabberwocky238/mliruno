use super::*;

/// `movaps`（寄存器、寄存器）
#[mlir::op(
    "x86.movaps_rr",
    asmfmt = "movaps $dst:xmm1, $src1:xmm2 \
        | movaps $dst:xmm1, $src1:xmm2",
    mcfmt = "0F 28 /r(dst, src1) \
        | 0F 29 /r(src1, dst)"
)]
#[derive(PartialEq)]
pub struct MovapsRr {
    pub src1: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
