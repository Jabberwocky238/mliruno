use super::*;

/// `wrssq`（内存、寄存器）
#[mlir::op(
    "x86.wrssq_mr",
    asmfmt = "wrssq $addr:m64, $src1:r64 \
        | wrssq $addr:m64, $src1:r64",
    mcfmt = "REX.W 0F 38 F6 /r(src1, addr) disp8*1 \
        | EVEX.128.MAP4.W1 66 /r(src1, addr) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct WrssqMr {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
}
