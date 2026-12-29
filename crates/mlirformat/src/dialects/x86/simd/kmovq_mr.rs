use super::*;

/// `kmovq`（内存、寄存器）
#[mlir::op(
    "x86.kmovq_mr",
    asmfmt = "kmovq $addr:m64, $src1:k2 \
        | kmovq $addr:m64, $src1:k2",
    mcfmt = "VEX.128.0F.W1 91 /r(src1, addr) disp8*1 \
        | EVEX.128.0F.W1 91 /r(src1, addr) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct KmovqMr {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
}
