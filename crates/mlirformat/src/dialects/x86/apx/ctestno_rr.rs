use super::*;

/// `ctestno`（寄存器、寄存器）
#[mlir::op(
    "x86.ctestno_rr",
    asmfmt = "ctestno {dfv} $src1:r16, $src2:r16 \
        | ctestno {dfv} $src1:r32, $src2:r32 \
        | ctestno {dfv} $src1:r64, $src2:r64 \
        | ctestno {dfv} $src1:r8, $src2:r8",
    mcfmt = "EVEX.128.66.MAP4.W0.SC1 85 /r(src2, src1) \
        | EVEX.128.MAP4.W0.SC1 85 /r(src2, src1) \
        | EVEX.128.MAP4.W1.SC1 85 /r(src2, src1) \
        | EVEX.128.MAP4.W0.SC1 84 /r(src2, src1)"
)]
#[derive(PartialEq)]
pub struct CtestnoRr {
    pub src1: ValueId,
    pub src2: ValueId,
    pub flags: ValueId,
    pub dfv: u8,
    pub enc: EncVariant,
    #[dtype]
    pub eflags: Eflags,
}
