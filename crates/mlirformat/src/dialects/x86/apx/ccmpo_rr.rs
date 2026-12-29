use super::*;

/// `ccmpo`（寄存器、寄存器）
#[mlir::op(
    "x86.ccmpo_rr",
    asmfmt = "ccmpo {dfv} $src1:r16, $src2:r16 \
        | ccmpo {dfv} $src1:r16, $src2:r16 \
        | ccmpo {dfv} $src1:r32, $src2:r32 \
        | ccmpo {dfv} $src1:r32, $src2:r32 \
        | ccmpo {dfv} $src1:r64, $src2:r64 \
        | ccmpo {dfv} $src1:r64, $src2:r64 \
        | ccmpo {dfv} $src1:r8, $src2:r8 \
        | ccmpo {dfv} $src1:r8, $src2:r8",
    mcfmt = "EVEX.128.66.MAP4.W0.SC0 39 /r(src2, src1) \
        | EVEX.128.66.MAP4.W0.SC0 3B /r(src1, src2) \
        | EVEX.128.MAP4.W0.SC0 39 /r(src2, src1) \
        | EVEX.128.MAP4.W0.SC0 3B /r(src1, src2) \
        | EVEX.128.MAP4.W1.SC0 39 /r(src2, src1) \
        | EVEX.128.MAP4.W1.SC0 3B /r(src1, src2) \
        | EVEX.128.MAP4.W0.SC0 38 /r(src2, src1) \
        | EVEX.128.MAP4.W0.SC0 3A /r(src1, src2)"
)]
#[derive(PartialEq)]
pub struct CcmpoRr {
    pub src1: ValueId,
    pub src2: ValueId,
    pub flags: ValueId,
    pub dfv: u8,
    pub enc: EncVariant,
    #[dtype]
    pub eflags: Eflags,
}
