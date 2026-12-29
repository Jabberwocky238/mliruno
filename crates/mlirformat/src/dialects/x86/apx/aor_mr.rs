use super::*;

/// `aor`（内存、寄存器）
#[mlir::op(
    "x86.aor_mr",
    asmfmt = "aor $addr:m32, $src1:r32 \
        | aor $addr:m64, $src1:r64 \
        | aor $addr:m32, $src1:r32 \
        | aor $addr:m64, $src1:r64",
    mcfmt = "F2 0F 38 FC /r(src1, addr) disp8*1 \
        | F2 REX.W 0F 38 FC /r(src1, addr) disp8*1 \
        | EVEX.128.F2.MAP4.W0 FC /r(src1, addr) disp8*1 \
        | EVEX.128.F2.MAP4.W1 FC /r(src1, addr) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct AorMr {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
}
