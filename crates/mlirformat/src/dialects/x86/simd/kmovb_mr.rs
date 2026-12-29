use super::*;

/// `kmovb`（内存、寄存器）
#[mlir::op(
    "x86.kmovb_mr",
    asmfmt = "kmovb $addr:m8, $src1:k2 \
        | kmovb $addr:m8, $src1:k2",
    mcfmt = "VEX.128.66.0F.W0 91 /r(src1, addr) disp8*1 \
        | EVEX.128.66.0F.W0 91 /r(src1, addr) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct KmovbMr {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
}
