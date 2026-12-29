use super::*;

/// `vmovq`（内存、寄存器）
#[mlir::op(
    "x86.vmovq_mr",
    asmfmt = "vmovq $addr:m64, $src1:xmm2 \
        | vmovq $addr:m64, $src1:xmm2",
    mcfmt = "VEX.128.66.0F.WIG D6 /r(src1, addr) \
        | EVEX.128.66.0F.W1 D6 /r(src1, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VmovqMr {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
}
