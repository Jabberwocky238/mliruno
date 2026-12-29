use super::*;

/// `movupd`（寄存器、寄存器）
#[mlir::op(
    "x86.movupd_rr",
    asmfmt = "movupd $dst:xmm1, $src1:xmm2 \
        | movupd $dst:xmm1, $src1:xmm2",
    mcfmt = "66 0F 10 /r(dst, src1) \
        | 66 0F 11 /r(src1, dst)"
)]
#[derive(PartialEq)]
pub struct MovupdRr {
    pub src1: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
