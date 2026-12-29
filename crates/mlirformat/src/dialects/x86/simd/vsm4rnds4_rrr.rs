use super::*;

/// `vsm4rnds4`（寄存器、寄存器、寄存器）
#[mlir::op(
    "x86.vsm4rnds4_rrr",
    asmfmt = "vsm4rnds4 $dst:xmm1, $src1:xmm2, $src2:xmm3 \
        | vsm4rnds4 $dst:ymm1, $src1:ymm2, $src2:ymm3 \
        | vsm4rnds4 $dst:xmm1, $src1:xmm2, $src2:xmm3 \
        | vsm4rnds4 $dst:ymm1, $src1:ymm2, $src2:ymm3 \
        | vsm4rnds4 $dst:zmm1, $src1:zmm2, $src2:zmm3",
    mcfmt = "VEX.128.F2.0F38.W0(src1) DA /r(dst, src2) \
        | VEX.256.F2.0F38.W0(src1) DA /r(dst, src2) \
        | EVEX.128.F2.0F38.W0(src1) DA /r(dst, src2) \
        | EVEX.256.F2.0F38.W0(src1) DA /r(dst, src2) \
        | EVEX.512.F2.0F38.W0(src1) DA /r(dst, src2)"
)]
#[derive(PartialEq)]
pub struct Vsm4rnds4Rrr {
    pub src1: ValueId,
    pub src2: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
