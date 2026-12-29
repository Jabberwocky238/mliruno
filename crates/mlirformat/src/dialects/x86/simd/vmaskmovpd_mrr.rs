use super::*;

/// `vmaskmovpd`（内存、寄存器、寄存器）
#[mlir::op(
    "x86.vmaskmovpd_mrr",
    asmfmt = "vmaskmovpd $addr:m128, $src1:xmm2, $src2:xmm3 \
        | vmaskmovpd $addr:m256, $src1:ymm2, $src2:ymm3",
    mcfmt = "VEX.128.66.0F38.W0(src1) 2F /r(src2, addr) \
        | VEX.256.66.0F38.W0(src1) 2F /r(src2, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VmaskmovpdMrr {
    pub src1: ValueId,
    pub src2: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
}
