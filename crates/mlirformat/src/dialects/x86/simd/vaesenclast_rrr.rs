use super::*;

/// `vaesenclast`（寄存器、寄存器、寄存器）
#[mlir::op(
    "x86.vaesenclast_rrr",
    asmfmt = "vaesenclast $dst:xmm1, $src1:xmm2, $src2:xmm3 \
        | vaesenclast $dst:ymm1, $src1:ymm2, $src2:ymm3 \
        | vaesenclast $dst:xmm1, $src1:xmm2, $src2:xmm3 \
        | vaesenclast $dst:ymm1, $src1:ymm2, $src2:ymm3 \
        | vaesenclast $dst:zmm1, $src1:zmm2, $src2:zmm3",
    mcfmt = "VEX.128.66.0F38.WIG(src1) DD /r(dst, src2) \
        | VEX.256.66.0F38.WIG(src1) DD /r(dst, src2) \
        | EVEX.128.66.0F38.W0(src1) DD /r(dst, src2) \
        | EVEX.256.66.0F38.W0(src1) DD /r(dst, src2) \
        | EVEX.512.66.0F38.W0(src1) DD /r(dst, src2)"
)]
#[derive(PartialEq)]
pub struct VaesenclastRrr {
    pub src1: ValueId,
    pub src2: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
