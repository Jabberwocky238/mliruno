use super::*;

/// `adc`（寄存器、寄存器、寄存器）
#[mlir::op(
    "x86.adc_rrr",
    asmfmt = "adc $dst:r8, $src2:r8, $src3:r8 \
        | adc $dst:r8, $src2:r8, $src3:r8 \
        | adc $dst:r16, $src2:r16, $src3:r16 \
        | adc $dst:r16, $src2:r16, $src3:r16 \
        | adc $dst:r32, $src2:r32, $src3:r32 \
        | adc $dst:r32, $src2:r32, $src3:r32 \
        | adc $dst:r64, $src2:r64, $src3:r64 \
        | adc $dst:r64, $src2:r64, $src3:r64",
    mcfmt = "w8: EVEX.128.MAP4.W0.ND({dst, src1}) 10 /r(src3, src2) \
        | w8: EVEX.128.MAP4.W0.ND({dst, src1}) 12 /r(src2, src3) \
        | w16: EVEX.128.66.MAP4.W0.ND({dst, src1}) 11 /r(src3, src2) \
        | w16: EVEX.128.66.MAP4.W0.ND({dst, src1}) 13 /r(src2, src3) \
        | w32: EVEX.128.MAP4.W0.ND(dst) 11 /r(src3, src2) \
        | w32: EVEX.128.MAP4.W0.ND(dst) 13 /r(src2, src3) \
        | w64: EVEX.128.MAP4.W1.ND(dst) 11 /r(src3, src2) \
        | w64: EVEX.128.MAP4.W1.ND(dst) 13 /r(src2, src3)"
)]
#[derive(PartialEq)]
pub struct AdcRrr {
    pub src1: Option<ValueId>,
    pub src2: ValueId,
    pub src3: ValueId,
    pub flags: ValueId,
    pub enc: EncVariant,
    pub width: OpWidth,
    #[dtype]
    pub dst: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
