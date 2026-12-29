use super::*;

/// `axor`（内存、寄存器）
#[mlir::op(
    "x86.axor_mr",
    asmfmt = "axor $addr:m32, $src1:r32 \
        | axor $addr:m64, $src1:r64 \
        | axor $addr:m32, $src1:r32 \
        | axor $addr:m64, $src1:r64",
    mcfmt = "F3 0F 38 FC /r(src1, addr) disp8*1 \
        | F3 REX.W 0F 38 FC /r(src1, addr) disp8*1 \
        | EVEX.128.F3.MAP4.W0 FC /r(src1, addr) disp8*1 \
        | EVEX.128.F3.MAP4.W1 FC /r(src1, addr) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct AxorMr {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
}
