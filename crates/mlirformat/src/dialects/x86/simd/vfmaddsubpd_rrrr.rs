use super::*;

/// `vfmaddsubpd`（寄存器、寄存器、寄存器、寄存器）
#[mlir::op(
    "x86.vfmaddsubpd_rrrr",
    asmfmt = "vfmaddsubpd $dst:xmm1, $src1:xmm2, $src2:xmm3, $src3:xmm4 \
        | vfmaddsubpd $dst:ymm1, $src1:ymm2, $src2:ymm3, $src3:ymm4 \
        | vfmaddsubpd $dst:xmm1, $src1:xmm2, $src2:xmm3, $src3:xmm4 \
        | vfmaddsubpd $dst:ymm1, $src1:ymm2, $src2:ymm3, $src3:ymm4",
    mcfmt = "VEX.128.66.0F3A.W1(src1) 5D /r(dst, src3) /is4(src2) \
        | VEX.256.66.0F3A.W1(src1) 5D /r(dst, src3) /is4(src2) \
        | VEX.128.66.0F3A.W0(src1) 5D /r(dst, src2) /is4(src3) \
        | VEX.256.66.0F3A.W0(src1) 5D /r(dst, src2) /is4(src3)"
)]
#[derive(PartialEq)]
pub struct VfmaddsubpdRrrr {
    pub src1: ValueId,
    pub src2: ValueId,
    pub src3: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
