use super::*;

/// `aadd`（内存、寄存器）
#[mlir::op(
    "x86.aadd_mr",
    asmfmt = "aadd $addr:m32, $src1:r32 \
        | aadd $addr:m64, $src1:r64 \
        | aadd $addr:m32, $src1:r32 \
        | aadd $addr:m64, $src1:r64",
    mcfmt = "0F 38 FC /r(src1, addr) disp8*1 \
        | REX.W 0F 38 FC /r(src1, addr) disp8*1 \
        | EVEX.128.MAP4.W0 FC /r(src1, addr) disp8*1 \
        | EVEX.128.MAP4.W1 FC /r(src1, addr) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct AaddMr {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
}
