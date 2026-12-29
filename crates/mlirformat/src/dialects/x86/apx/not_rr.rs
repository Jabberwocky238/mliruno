use super::*;

/// `not`（寄存器、寄存器）
#[mlir::op(
    "x86.not_rr",
    asmfmt = "not $dst:r8, $src2:r8 \
        | not $dst:r16, $src2:r16 \
        | not $dst:r32, $src2:r32 \
        | not $dst:r64, $src2:r64",
    mcfmt = "w8: EVEX.128.MAP4.W0.ND({dst, src1}) F6 /2(src2) \
        | w16: EVEX.128.66.MAP4.W0.ND({dst, src1}) F7 /2(src2) \
        | w32: EVEX.128.MAP4.W0.ND(dst) F7 /2(src2) \
        | w64: EVEX.128.MAP4.W1.ND(dst) F7 /2(src2)"
)]
#[derive(PartialEq)]
pub struct NotRr {
    pub src1: Option<ValueId>,
    pub src2: ValueId,
    pub enc: EncVariant,
    pub width: OpWidth,
    #[dtype]
    pub dst: Gpr,
}
