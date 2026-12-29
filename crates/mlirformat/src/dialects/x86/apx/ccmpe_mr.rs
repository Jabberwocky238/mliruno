use super::*;

/// `ccmpe`（内存、寄存器）
#[mlir::op(
    "x86.ccmpe_mr",
    asmfmt = "ccmpe {dfv} $addr:m16, $src1:r16 \
        | ccmpe {dfv} $addr:m32, $src1:r32 \
        | ccmpe {dfv} $addr:m64, $src1:r64 \
        | ccmpe {dfv} $addr:m8, $src1:r8",
    mcfmt = "EVEX.128.66.MAP4.W0.SC4 39 /r(src1, addr) disp8*1 \
        | EVEX.128.MAP4.W0.SC4 39 /r(src1, addr) disp8*1 \
        | EVEX.128.MAP4.W1.SC4 39 /r(src1, addr) disp8*1 \
        | EVEX.128.MAP4.W0.SC4 38 /r(src1, addr) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct CcmpeMr {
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
