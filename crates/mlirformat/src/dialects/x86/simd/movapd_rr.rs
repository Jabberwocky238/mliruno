use super::*;

/// `movapd`（寄存器、寄存器）
#[mlir::op(
    "x86.movapd_rr",
    asmfmt = "movapd $dst:xmm1, $src1:xmm2 \
        | movapd $dst:xmm1, $src1:xmm2",
    mcfmt = "66 0F 28 /r(dst, src1) \
        | 66 0F 29 /r(src1, dst)"
)]
#[derive(PartialEq)]
pub struct MovapdRr {
    pub src1: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
