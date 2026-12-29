use super::*;

/// `vmovsd`（内存、寄存器）
#[mlir::op(
    "x86.vmovsd_mr",
    asmfmt = "vmovsd $addr:m64, $src1:xmm2 \
        | vmovsd $addr:m64 {k1}, $src1:xmm2",
    mcfmt = "VEX.LIG.F2.0F.WIG 11 /r(src1, addr) \
        | EVEX.LIG.F2.0F.W1 11 /r(src1, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VmovsdMr {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
}
