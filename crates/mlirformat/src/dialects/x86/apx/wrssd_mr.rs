use super::*;

/// `wrssd`（内存、寄存器）
#[mlir::op(
    "x86.wrssd_mr",
    asmfmt = "wrssd $addr:m32, $src1:r32 \
        | wrssd $addr:m32, $src1:r32",
    mcfmt = "0F 38 F6 /r(src1, addr) disp8*1 \
        | EVEX.128.MAP4.W0 66 /r(src1, addr) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct WrssdMr {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
}
