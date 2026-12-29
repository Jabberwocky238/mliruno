use super::*;

/// `vpandn`（寄存器、寄存器、寄存器）
#[mlir::op(
    "x86.vpandn_rrr",
    asmfmt = "vpandn $dst:xmm1, $src1:xmm2, $src2:xmm3 \
        | vpandn $dst:ymm1, $src1:ymm2, $src2:ymm3",
    mcfmt = "VEX.128.66.0F.WIG(src1) DF /r(dst, src2) \
        | VEX.256.66.0F.WIG(src1) DF /r(dst, src2)"
)]
#[derive(PartialEq)]
pub struct VpandnRrr {
    pub src1: ValueId,
    pub src2: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
