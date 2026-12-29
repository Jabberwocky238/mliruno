use super::*;

/// `cfcmovp`（内存、寄存器）
#[mlir::op(
    "x86.cfcmovp_mr",
    asmfmt = "cfcmovp $addr:m16, $src1:r16 \
        | cfcmovp $addr:m32, $src1:r32 \
        | cfcmovp $addr:m64, $src1:r64",
    mcfmt = "EVEX.128.66.MAP4.W0.NF 4A /r(src1, addr) disp8*1 \
        | EVEX.128.MAP4.W0.NF 4A /r(src1, addr) disp8*1 \
        | EVEX.128.MAP4.W1.NF 4A /r(src1, addr) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct CfcmovpMr {
    pub src1: ValueId,
    pub flags: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
}
