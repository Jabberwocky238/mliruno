use super::*;

/// `tilestored`（内存、寄存器）
#[mlir::op(
    "x86.tilestored_mr",
    asmfmt = "tilestored $addr:sibmem, $src1:tmm2 \
        | tilestored $addr:sibmem, $src1:tmm2",
    mcfmt = "VEX.128.F3.0F38.W0 4B /r(src1, addr) disp8*1 \
        | EVEX.128.F3.0F38.W0 4B /r(src1, addr) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct TilestoredMr {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
}
