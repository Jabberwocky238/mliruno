use super::*;

/// `vpcmpeqw`（寄存器、寄存器、寄存器）
#[mlir::op(
    "x86.vpcmpeqw_rrr",
    asmfmt = "vpcmpeqw $dst:xmm1, $src1:xmm2, $src2:xmm3 \
        | vpcmpeqw $dst:ymm1, $src1:ymm2, $src2:ymm3",
    mcfmt = "VEX.128.66.0F.WIG(src1) 75 /r(dst, src2) \
        | VEX.256.66.0F.WIG(src1) 75 /r(dst, src2)"
)]
#[derive(PartialEq)]
pub struct VpcmpeqwRrr {
    pub src1: ValueId,
    pub src2: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
