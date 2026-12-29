use super::*;

/// `cfcmove`（内存、寄存器）
#[mlir::op(
    "x86.cfcmove_mr",
    asmfmt = "cfcmove $addr:m16, $src1:r16 \
        | cfcmove $addr:m32, $src1:r32 \
        | cfcmove $addr:m64, $src1:r64",
    mcfmt = "EVEX.128.66.MAP4.W0.NF 44 /r(src1, addr) disp8*1 \
        | EVEX.128.MAP4.W0.NF 44 /r(src1, addr) disp8*1 \
        | EVEX.128.MAP4.W1.NF 44 /r(src1, addr) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct CfcmoveMr {
    pub src1: ValueId,
    pub flags: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
}
