use super::*;

/// `vfmaddsubps`（寄存器、寄存器、寄存器、内存）
#[mlir::op(
    "x86.vfmaddsubps_rrrm",
    asmfmt = "vfmaddsubps $dst:xmm1, $src1:xmm2, $src2:xmm3, $addr:m128 \
        | vfmaddsubps $dst:ymm1, $src1:ymm2, $src2:ymm3, $addr:m256",
    mcfmt = "VEX.128.66.0F3A.W1(src1) 5C /r(dst, addr) /is4(src2) \
        | VEX.256.66.0F3A.W1(src1) 5C /r(dst, addr) /is4(src2)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VfmaddsubpsRrrm {
    pub src1: ValueId,
    pub src2: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
