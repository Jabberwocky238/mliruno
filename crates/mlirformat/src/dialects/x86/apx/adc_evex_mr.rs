use super::*;

/// `adc`（内存、寄存器）
#[mlir::op(
    "x86.adc_evex_mr",
    asmfmt = "{evex} adc $addr:m16, $src1:r16 \
        | {evex} adc $addr:m32, $src1:r32 \
        | {evex} adc $addr:m64, $src1:r64 \
        | {evex} adc $addr:m8, $src1:r8",
    mcfmt = "EVEX.128.66.MAP4.W0 11 /r(src1, addr) disp8*1 \
        | EVEX.128.MAP4.W0 11 /r(src1, addr) disp8*1 \
        | EVEX.128.MAP4.W1 11 /r(src1, addr) disp8*1 \
        | EVEX.128.MAP4.W0 10 /r(src1, addr) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct AdcEvexMr {
    pub src1: ValueId,
    pub flags: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
    #[dtype]
    pub eflags: Eflags,
}
