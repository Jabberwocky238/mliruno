use super::*;

/// `vfnmsubsd`（寄存器、寄存器、寄存器、寄存器）
#[mlir::op(
    "x86.vfnmsubsd_rrrr",
    asmfmt = "vfnmsubsd $dst:xmm1, $src1:xmm2, $src2:xmm3, $src3:xmm4 \
        | vfnmsubsd $dst:xmm1, $src1:xmm2, $src2:xmm3, $src3:xmm4",
    mcfmt = "VEX.LIG.66.0F3A.W1(src1) 7F /r(dst, src3) /is4(src2) \
        | VEX.LIG.66.0F3A.W0(src1) 7F /r(dst, src2) /is4(src3)"
)]
#[derive(PartialEq)]
pub struct VfnmsubsdRrrr {
    pub src1: ValueId,
    pub src2: ValueId,
    pub src3: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
