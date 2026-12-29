use super::*;

/// `vpcmpeqq`（寄存器、寄存器、内存）
#[mlir::op(
    "x86.vpcmpeqq_rrm",
    asmfmt = "vpcmpeqq $dst:xmm1, $src1:xmm2, $addr:m128 \
        | vpcmpeqq $dst:ymm1, $src1:ymm2, $addr:m256",
    mcfmt = "VEX.128.66.0F38.WIG(src1) 29 /r(dst, addr) \
        | VEX.256.66.0F38.WIG(src1) 29 /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VpcmpeqqRrm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
