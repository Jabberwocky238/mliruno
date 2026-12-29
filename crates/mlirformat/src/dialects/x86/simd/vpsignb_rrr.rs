use super::*;

/// `vpsignb`（寄存器、寄存器、寄存器）
#[mlir::op(
    "x86.vpsignb_rrr",
    asmfmt = "vpsignb $dst:xmm1, $src1:xmm2, $src2:xmm3 \
        | vpsignb $dst:ymm1, $src1:ymm2, $src2:ymm3",
    mcfmt = "VEX.128.66.0F38.WIG(src1) 08 /r(dst, src2) \
        | VEX.256.66.0F38.WIG(src1) 08 /r(dst, src2)"
)]
#[derive(PartialEq)]
pub struct VpsignbRrr {
    pub src1: ValueId,
    pub src2: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
