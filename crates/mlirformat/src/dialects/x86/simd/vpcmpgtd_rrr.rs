use super::*;

/// `vpcmpgtd`（寄存器、寄存器、寄存器）
#[mlir::op(
    "x86.vpcmpgtd_rrr",
    asmfmt = "vpcmpgtd $dst:xmm1, $src1:xmm2, $src2:xmm3 \
        | vpcmpgtd $dst:ymm1, $src1:ymm2, $src2:ymm3",
    mcfmt = "VEX.128.66.0F.WIG(src1) 66 /r(dst, src2) \
        | VEX.256.66.0F.WIG(src1) 66 /r(dst, src2)"
)]
#[derive(PartialEq)]
pub struct VpcmpgtdRrr {
    pub src1: ValueId,
    pub src2: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
