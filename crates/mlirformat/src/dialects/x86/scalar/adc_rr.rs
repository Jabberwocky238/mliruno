use super::*;

/// `adc`（寄存器、寄存器）
#[mlir::op(
    "x86.adc_rr",
    asmfmt = "adc $dst:r16, $src2:r16 \
        | lock adc $dst:r16, $src2:r16 \
        | adc $dst:r32, $src2:r32 \
        | lock adc $dst:r32, $src2:r32 \
        | adc $dst:r64, $src2:r64 \
        | lock adc $dst:r64, $src2:r64 \
        | adc $dst:r8, $src2:r8 \
        | lock adc $dst:r8, $src2:r8 \
        | adc $dst:r16, $src2:r16 \
        | adc $dst:r32, $src2:r32 \
        | adc $dst:r64, $src2:r64 \
        | adc $dst:r8, $src2:r8",
    mcfmt = "66 11 /r(src2, {dst, src1}) o16 \
        | F0 66 11 /r(src2, {dst, src1}) o16 \
        | 11 /r(src2, {dst, src1}) o32 \
        | F0 11 /r(src2, {dst, src1}) o32 \
        | REX.W 11 /r(src2, {dst, src1}) \
        | F0 REX.W 11 /r(src2, {dst, src1}) \
        | 10 /r(src2, {dst, src1}) \
        | F0 10 /r(src2, {dst, src1}) \
        | 66 13 /r({dst, src1}, src2) o16 \
        | 13 /r({dst, src1}, src2) o32 \
        | REX.W 13 /r({dst, src1}, src2) \
        | 12 /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct AdcRr {
    pub src1: ValueId,
    pub src2: ValueId,
    pub flags: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
