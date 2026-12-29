use super::*;

/// `sbb`（内存、寄存器）
#[mlir::op(
    "x86.sbb_evex_mr",
    asmfmt = "{evex} sbb $addr:m16, $src1:r16 \
        | {evex} sbb $addr:m32, $src1:r32 \
        | {evex} sbb $addr:m64, $src1:r64 \
        | {evex} sbb $addr:m8, $src1:r8",
    mcfmt = "EVEX.128.66.MAP4.W0 19 /r(src1, addr) disp8*1 \
        | EVEX.128.MAP4.W0 19 /r(src1, addr) disp8*1 \
        | EVEX.128.MAP4.W1 19 /r(src1, addr) disp8*1 \
        | EVEX.128.MAP4.W0 18 /r(src1, addr) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct SbbEvexMr {
    pub src1: ValueId,
    pub flags: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
    #[dtype]
    pub eflags: Eflags,
}
