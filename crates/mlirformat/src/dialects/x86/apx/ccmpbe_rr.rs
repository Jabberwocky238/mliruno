use super::*;

/// `ccmpbe`（寄存器、寄存器）
#[mlir::op(
    "x86.ccmpbe_rr",
    asmfmt = "ccmpbe {dfv} $src1:r16, $src2:r16 \
        | ccmpbe {dfv} $src1:r16, $src2:r16 \
        | ccmpbe {dfv} $src1:r32, $src2:r32 \
        | ccmpbe {dfv} $src1:r32, $src2:r32 \
        | ccmpbe {dfv} $src1:r64, $src2:r64 \
        | ccmpbe {dfv} $src1:r64, $src2:r64 \
        | ccmpbe {dfv} $src1:r8, $src2:r8 \
        | ccmpbe {dfv} $src1:r8, $src2:r8",
    mcfmt = "EVEX.128.66.MAP4.W0.SC6 39 /r(src2, src1) \
        | EVEX.128.66.MAP4.W0.SC6 3B /r(src1, src2) \
        | EVEX.128.MAP4.W0.SC6 39 /r(src2, src1) \
        | EVEX.128.MAP4.W0.SC6 3B /r(src1, src2) \
        | EVEX.128.MAP4.W1.SC6 39 /r(src2, src1) \
        | EVEX.128.MAP4.W1.SC6 3B /r(src1, src2) \
        | EVEX.128.MAP4.W0.SC6 38 /r(src2, src1) \
        | EVEX.128.MAP4.W0.SC6 3A /r(src1, src2)"
)]
#[derive(PartialEq)]
pub struct CcmpbeRr {
    pub src1: ValueId,
    pub src2: ValueId,
    pub flags: ValueId,
    pub dfv: u8,
    pub enc: EncVariant,
    #[dtype]
    pub eflags: Eflags,
}
