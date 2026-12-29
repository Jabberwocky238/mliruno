use super::*;

/// `vmovss`（内存、寄存器）
#[mlir::op(
    "x86.vmovss_mr",
    asmfmt = "vmovss $addr:m32, $src1:xmm2 \
        | vmovss $addr:m32 {k1}, $src1:xmm2",
    mcfmt = "VEX.LIG.F3.0F.WIG 11 /r(src1, addr) \
        | EVEX.LIG.F3.0F.W0 11 /r(src1, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VmovssMr {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
}
