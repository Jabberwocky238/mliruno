use super::*;

/// `movss`（寄存器、寄存器）
#[mlir::op(
    "x86.movss_rr",
    asmfmt = "movss $dst:xmm1, $src2:xmm2 \
        | movss $dst:xmm1, $src2:xmm2",
    mcfmt = "F3 0F 10 /r({dst, src1}, src2) \
        | F3 0F 11 /r(src2, {dst, src1})"
)]
#[derive(PartialEq)]
pub struct MovssRr {
    pub src1: ValueId,
    pub src2: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
