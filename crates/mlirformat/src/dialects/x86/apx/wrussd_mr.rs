use super::*;

/// `wrussd`（内存、寄存器）
#[mlir::op(
    "x86.wrussd_mr",
    asmfmt = "wrussd $addr:m32, $src1:r32 \
        | wrussd $addr:m32, $src1:r32",
    mcfmt = "66 0F 38 F5 /r(src1, addr) disp8*1 \
        | EVEX.128.66.MAP4.W0 65 /r(src1, addr) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct WrussdMr {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
}
