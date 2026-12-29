use super::*;

/// `ctesto`（寄存器、寄存器）
#[mlir::op(
    "x86.ctesto_rr",
    asmfmt = "ctesto {dfv} $src1:r16, $src2:r16 \
        | ctesto {dfv} $src1:r32, $src2:r32 \
        | ctesto {dfv} $src1:r64, $src2:r64 \
        | ctesto {dfv} $src1:r8, $src2:r8",
    mcfmt = "EVEX.128.66.MAP4.W0.SC0 85 /r(src2, src1) \
        | EVEX.128.MAP4.W0.SC0 85 /r(src2, src1) \
        | EVEX.128.MAP4.W1.SC0 85 /r(src2, src1) \
        | EVEX.128.MAP4.W0.SC0 84 /r(src2, src1)"
)]
#[derive(PartialEq)]
pub struct CtestoRr {
    pub src1: ValueId,
    pub src2: ValueId,
    pub flags: ValueId,
    pub dfv: u8,
    pub enc: EncVariant,
    #[dtype]
    pub eflags: Eflags,
}
