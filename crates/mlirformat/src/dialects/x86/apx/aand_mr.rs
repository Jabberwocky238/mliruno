use super::*;

/// `aand`（内存、寄存器）
#[mlir::op(
    "x86.aand_mr",
    asmfmt = "aand $addr:m32, $src1:r32 \
        | aand $addr:m64, $src1:r64 \
        | aand $addr:m32, $src1:r32 \
        | aand $addr:m64, $src1:r64",
    mcfmt = "66 0F 38 FC /r(src1, addr) disp8*1 \
        | 66 REX.W 0F 38 FC /r(src1, addr) disp8*1 \
        | EVEX.128.66.MAP4.W0 FC /r(src1, addr) disp8*1 \
        | EVEX.128.66.MAP4.W1 FC /r(src1, addr) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct AandMr {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
}
