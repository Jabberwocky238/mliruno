use super::*;

/// `ccmple`（内存、寄存器）
#[mlir::op(
    "x86.ccmple_mr",
    asmfmt = "ccmple {dfv} $addr:m16, $src1:r16 \
        | ccmple {dfv} $addr:m32, $src1:r32 \
        | ccmple {dfv} $addr:m64, $src1:r64 \
        | ccmple {dfv} $addr:m8, $src1:r8",
    mcfmt = "EVEX.128.66.MAP4.W0.SC14 39 /r(src1, addr) disp8*1 \
        | EVEX.128.MAP4.W0.SC14 39 /r(src1, addr) disp8*1 \
        | EVEX.128.MAP4.W1.SC14 39 /r(src1, addr) disp8*1 \
        | EVEX.128.MAP4.W0.SC14 38 /r(src1, addr) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct CcmpleMr {
    pub src1: ValueId,
    pub flags: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub dfv: u8,
    pub enc: EncVariant,
    #[dtype]
    pub eflags: Eflags,
}
