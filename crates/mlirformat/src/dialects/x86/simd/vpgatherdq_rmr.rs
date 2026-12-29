use super::*;

/// `vpgatherdq`（寄存器、内存、寄存器）
#[mlir::op(
    "x86.vpgatherdq_rmr",
    asmfmt = "vpgatherdq $dst:xmm1, $addr:vm64x, $dst2:xmm3 \
        | vpgatherdq $dst:ymm1, $addr:vm64x, $dst2:ymm3",
    mcfmt = "VEX.128.66.0F38.W1({dst2, src2}) 90 /r({dst, src1}, addr) \
        | VEX.256.66.0F38.W1({dst2, src2}) 90 /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VpgatherdqRmr {
    pub src1: ValueId,
    pub src2: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
    #[dtype]
    pub dst2: Vreg,
}
