use super::*;

/// `kmovd`（内存、寄存器）
#[mlir::op(
    "x86.kmovd_mr",
    asmfmt = "kmovd $addr:m32, $src1:k2 \
        | kmovd $addr:m32, $src1:k2",
    mcfmt = "VEX.128.66.0F.W1 91 /r(src1, addr) disp8*1 \
        | EVEX.128.66.0F.W1 91 /r(src1, addr) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct KmovdMr {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
}
