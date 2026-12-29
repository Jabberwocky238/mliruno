use super::*;

/// `kmovw`（内存、寄存器）
#[mlir::op(
    "x86.kmovw_mr",
    asmfmt = "kmovw $addr:m16, $src1:k2 \
        | kmovw $addr:m16, $src1:k2",
    mcfmt = "VEX.128.0F.W0 91 /r(src1, addr) disp8*1 \
        | EVEX.128.0F.W0 91 /r(src1, addr) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct KmovwMr {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
}
