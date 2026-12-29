use super::*;

/// `vpcmpgtq`（寄存器、寄存器、内存）
#[mlir::op(
    "x86.vpcmpgtq_rrm",
    asmfmt = "vpcmpgtq $dst:xmm1, $src1:xmm2, $addr:m128 \
        | vpcmpgtq $dst:ymm1, $src1:ymm2, $addr:m256",
    mcfmt = "VEX.128.66.0F38.WIG(src1) 37 /r(dst, addr) \
        | VEX.256.66.0F38.WIG(src1) 37 /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VpcmpgtqRrm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
