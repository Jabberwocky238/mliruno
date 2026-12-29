use super::*;

/// `cfcmovbe`（内存、寄存器）
#[mlir::op(
    "x86.cfcmovbe_mr",
    asmfmt = "cfcmovbe $addr:m16, $src1:r16 \
        | cfcmovbe $addr:m32, $src1:r32 \
        | cfcmovbe $addr:m64, $src1:r64",
    mcfmt = "EVEX.128.66.MAP4.W0.NF 46 /r(src1, addr) disp8*1 \
        | EVEX.128.MAP4.W0.NF 46 /r(src1, addr) disp8*1 \
        | EVEX.128.MAP4.W1.NF 46 /r(src1, addr) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct CfcmovbeMr {
    pub src1: ValueId,
    pub flags: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
}
