use super::*;

/// `vmovlpd`（内存、寄存器）
#[mlir::op(
    "x86.vmovlpd_mr",
    asmfmt = "vmovlpd $addr:m64, $src1:xmm2 \
        | vmovlpd $addr:m64, $src1:xmm2",
    mcfmt = "VEX.128.66.0F.WIG 13 /r(src1, addr) \
        | EVEX.128.66.0F.W1 13 /r(src1, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VmovlpdMr {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
}
