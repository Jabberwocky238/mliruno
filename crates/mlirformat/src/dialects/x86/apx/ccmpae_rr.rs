use super::*;

/// `ccmpae`（寄存器、寄存器）
#[mlir::op(
    "x86.ccmpae_rr",
    asmfmt = "ccmpae {dfv} $src1:r16, $src2:r16 \
        | ccmpae {dfv} $src1:r16, $src2:r16 \
        | ccmpae {dfv} $src1:r32, $src2:r32 \
        | ccmpae {dfv} $src1:r32, $src2:r32 \
        | ccmpae {dfv} $src1:r64, $src2:r64 \
        | ccmpae {dfv} $src1:r64, $src2:r64 \
        | ccmpae {dfv} $src1:r8, $src2:r8 \
        | ccmpae {dfv} $src1:r8, $src2:r8",
    mcfmt = "EVEX.128.66.MAP4.W0.SC3 39 /r(src2, src1) \
        | EVEX.128.66.MAP4.W0.SC3 3B /r(src1, src2) \
        | EVEX.128.MAP4.W0.SC3 39 /r(src2, src1) \
        | EVEX.128.MAP4.W0.SC3 3B /r(src1, src2) \
        | EVEX.128.MAP4.W1.SC3 39 /r(src2, src1) \
        | EVEX.128.MAP4.W1.SC3 3B /r(src1, src2) \
        | EVEX.128.MAP4.W0.SC3 38 /r(src2, src1) \
        | EVEX.128.MAP4.W0.SC3 3A /r(src1, src2)"
)]
#[derive(PartialEq)]
pub struct CcmpaeRr {
    pub src1: ValueId,
    pub src2: ValueId,
    pub flags: ValueId,
    pub dfv: u8,
    pub enc: EncVariant,
    #[dtype]
    pub eflags: Eflags,
}
