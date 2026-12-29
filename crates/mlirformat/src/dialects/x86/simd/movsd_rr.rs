use super::*;

/// `movsd`（寄存器、寄存器）
#[mlir::op(
    "x86.movsd_rr",
    asmfmt = "movsd $dst:xmm1, $src2:xmm2 \
        | movsd $dst:xmm1, $src2:xmm2",
    mcfmt = "F2 0F 10 /r({dst, src1}, src2) \
        | F2 0F 11 /r(src2, {dst, src1})"
)]
#[derive(PartialEq)]
pub struct MovsdRr {
    pub src1: ValueId,
    pub src2: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
