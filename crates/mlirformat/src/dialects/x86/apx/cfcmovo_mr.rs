use super::*;

/// `cfcmovo`（内存、寄存器）
#[mlir::op(
    "x86.cfcmovo_mr",
    asmfmt = "cfcmovo $addr:m16, $src1:r16 \
        | cfcmovo $addr:m32, $src1:r32 \
        | cfcmovo $addr:m64, $src1:r64",
    mcfmt = "EVEX.128.66.MAP4.W0.NF 40 /r(src1, addr) disp8*1 \
        | EVEX.128.MAP4.W0.NF 40 /r(src1, addr) disp8*1 \
        | EVEX.128.MAP4.W1.NF 40 /r(src1, addr) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct CfcmovoMr {
    pub src1: ValueId,
    pub flags: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
}
