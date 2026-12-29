use super::*;

/// `ctestge`（寄存器、寄存器）
#[mlir::op(
    "x86.ctestge_rr",
    asmfmt = "ctestge {dfv} $src1:r16, $src2:r16 \
        | ctestge {dfv} $src1:r32, $src2:r32 \
        | ctestge {dfv} $src1:r64, $src2:r64 \
        | ctestge {dfv} $src1:r8, $src2:r8",
    mcfmt = "EVEX.128.66.MAP4.W0.SC13 85 /r(src2, src1) \
        | EVEX.128.MAP4.W0.SC13 85 /r(src2, src1) \
        | EVEX.128.MAP4.W1.SC13 85 /r(src2, src1) \
        | EVEX.128.MAP4.W0.SC13 84 /r(src2, src1)"
)]
#[derive(PartialEq)]
pub struct CtestgeRr {
    pub src1: ValueId,
    pub src2: ValueId,
    pub flags: ValueId,
    pub dfv: u8,
    pub enc: EncVariant,
    #[dtype]
    pub eflags: Eflags,
}
