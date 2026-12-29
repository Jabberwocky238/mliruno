use super::*;

/// `movups`（寄存器、寄存器）
#[mlir::op(
    "x86.movups_rr",
    asmfmt = "movups $dst:xmm1, $src1:xmm2 \
        | movups $dst:xmm1, $src1:xmm2",
    mcfmt = "0F 10 /r(dst, src1) \
        | 0F 11 /r(src1, dst)"
)]
#[derive(PartialEq)]
pub struct MovupsRr {
    pub src1: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
