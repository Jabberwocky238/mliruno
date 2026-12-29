use super::*;

/// `adcx`（寄存器、寄存器、寄存器）
#[mlir::op(
    "x86.adcx_rrr",
    asmfmt = "adcx $dst:r32, $src1:r32, $src2:r32 \
        | adcx $dst:r64, $src1:r64, $src2:r64",
    mcfmt = "EVEX.128.66.MAP4.W0.ND(dst) 66 /r(src1, src2) \
        | EVEX.128.66.MAP4.W1.ND(dst) 66 /r(src1, src2)"
)]
#[derive(PartialEq)]
pub struct AdcxRrr {
    pub src1: ValueId,
    pub src2: ValueId,
    pub flags: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
