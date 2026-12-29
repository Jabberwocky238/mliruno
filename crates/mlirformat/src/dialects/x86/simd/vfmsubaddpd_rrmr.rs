use super::*;

/// `vfmsubaddpd`（寄存器、寄存器、内存、寄存器）
#[mlir::op(
    "x86.vfmsubaddpd_rrmr",
    asmfmt = "vfmsubaddpd $dst:xmm1, $src1:xmm2, $addr:m128, $src2:xmm4 \
        | vfmsubaddpd $dst:ymm1, $src1:ymm2, $addr:m256, $src2:ymm4",
    mcfmt = "VEX.128.66.0F3A.W0(src1) 5F /r(dst, addr) /is4(src2) \
        | VEX.256.66.0F3A.W0(src1) 5F /r(dst, addr) /is4(src2)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VfmsubaddpdRrmr {
    pub src1: ValueId,
    pub src2: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
