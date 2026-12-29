use super::*;

/// `vpcmpgtd`（寄存器、寄存器、内存）
#[mlir::op(
    "x86.vpcmpgtd_rrm",
    asmfmt = "vpcmpgtd $dst:xmm1, $src1:xmm2, $addr:m128 \
        | vpcmpgtd $dst:ymm1, $src1:ymm2, $addr:m256",
    mcfmt = "VEX.128.66.0F.WIG(src1) 66 /r(dst, addr) \
        | VEX.256.66.0F.WIG(src1) 66 /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VpcmpgtdRrm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
