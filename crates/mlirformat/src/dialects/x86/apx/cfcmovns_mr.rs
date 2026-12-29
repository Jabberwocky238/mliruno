use super::*;

/// `cfcmovns`（内存、寄存器）
#[mlir::op(
    "x86.cfcmovns_mr",
    asmfmt = "cfcmovns $addr:m16, $src1:r16 \
        | cfcmovns $addr:m32, $src1:r32 \
        | cfcmovns $addr:m64, $src1:r64",
    mcfmt = "EVEX.128.66.MAP4.W0.NF 49 /r(src1, addr) disp8*1 \
        | EVEX.128.MAP4.W0.NF 49 /r(src1, addr) disp8*1 \
        | EVEX.128.MAP4.W1.NF 49 /r(src1, addr) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct CfcmovnsMr {
    pub src1: ValueId,
    pub flags: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
}
