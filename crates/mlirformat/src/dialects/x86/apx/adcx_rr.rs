use super::*;

/// `adcx`（寄存器、寄存器）
#[mlir::op(
    "x86.adcx_rr",
    asmfmt = "adcx $dst:r32, $src2:r32 \
        | adcx $dst:r64, $src2:r64 \
        | adcx $dst:r32, $src2:r32 \
        | adcx $dst:r64, $src2:r64",
    mcfmt = "66 0F 38 F6 /r({dst, src1}, src2) \
        | 66 REX.W 0F 38 F6 /r({dst, src1}, src2) \
        | EVEX.128.66.MAP4.W0 66 /r({dst, src1}, src2) \
        | EVEX.128.66.MAP4.W1 66 /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct AdcxRr {
    pub src1: ValueId,
    pub src2: ValueId,
    pub flags: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
