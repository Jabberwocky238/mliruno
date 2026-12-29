use super::*;

/// `wrussq`（内存、寄存器）
#[mlir::op(
    "x86.wrussq_mr",
    asmfmt = "wrussq $addr:m64, $src1:r64 \
        | wrussq $addr:m64, $src1:r64",
    mcfmt = "66 REX.W 0F 38 F5 /r(src1, addr) disp8*1 \
        | EVEX.128.66.MAP4.W1 65 /r(src1, addr) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct WrussqMr {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
}
