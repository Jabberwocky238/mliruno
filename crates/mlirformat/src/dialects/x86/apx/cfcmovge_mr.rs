use super::*;

/// `cfcmovge`（内存、寄存器）
#[mlir::op(
    "x86.cfcmovge_mr",
    asmfmt = "cfcmovge $addr:m16, $src1:r16 \
        | cfcmovge $addr:m32, $src1:r32 \
        | cfcmovge $addr:m64, $src1:r64",
    mcfmt = "EVEX.128.66.MAP4.W0.NF 4D /r(src1, addr) disp8*1 \
        | EVEX.128.MAP4.W0.NF 4D /r(src1, addr) disp8*1 \
        | EVEX.128.MAP4.W1.NF 4D /r(src1, addr) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct CfcmovgeMr {
    pub src1: ValueId,
    pub flags: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
}
