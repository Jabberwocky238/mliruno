use super::*;

/// `vpcmpeqw`（寄存器、寄存器、内存）
#[mlir::op(
    "x86.vpcmpeqw_rrm",
    asmfmt = "vpcmpeqw $dst:xmm1, $src1:xmm2, $addr:m128 \
        | vpcmpeqw $dst:ymm1, $src1:ymm2, $addr:m256",
    mcfmt = "VEX.128.66.0F.WIG(src1) 75 /r(dst, addr) \
        | VEX.256.66.0F.WIG(src1) 75 /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VpcmpeqwRrm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
