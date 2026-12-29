use super::*;

/// `adc`（寄存器、寄存器）
#[mlir::op(
    "x86.adc_evex_rr",
    asmfmt = "{evex} adc $dst:r16, $src2:r16 \
        | {evex} adc $dst:r32, $src2:r32 \
        | {evex} adc $dst:r64, $src2:r64 \
        | {evex} adc $dst:r8, $src2:r8 \
        | {evex} adc $dst:r16, $src2:r16 \
        | {evex} adc $dst:r32, $src2:r32 \
        | {evex} adc $dst:r64, $src2:r64 \
        | {evex} adc $dst:r8, $src2:r8",
    mcfmt = "EVEX.128.66.MAP4.W0 11 /r(src2, {dst, src1}) \
        | EVEX.128.MAP4.W0 11 /r(src2, {dst, src1}) \
        | EVEX.128.MAP4.W1 11 /r(src2, {dst, src1}) \
        | EVEX.128.MAP4.W0 10 /r(src2, {dst, src1}) \
        | EVEX.128.66.MAP4.W0 13 /r({dst, src1}, src2) \
        | EVEX.128.MAP4.W0 13 /r({dst, src1}, src2) \
        | EVEX.128.MAP4.W1 13 /r({dst, src1}, src2) \
        | EVEX.128.MAP4.W0 12 /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct AdcEvexRr {
    pub src1: ValueId,
    pub src2: ValueId,
    pub flags: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
