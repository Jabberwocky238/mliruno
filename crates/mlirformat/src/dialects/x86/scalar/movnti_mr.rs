use super::*;

/// `movnti`（内存、寄存器）
#[mlir::op(
    "x86.movnti_mr",
    asmfmt = "movnti $addr:m64, $src1:r64 \
        | movnti $addr:m32, $src1:r32",
    mcfmt = "REX.W 0F C3 /r(src1, addr) \
        | 0F C3 /r(src1, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct MovntiMr {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
}
