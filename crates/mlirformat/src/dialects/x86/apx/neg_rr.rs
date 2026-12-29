use super::*;

/// `neg`（寄存器、寄存器）
#[mlir::op(
    "x86.neg_rr",
    asmfmt = "neg $dst:r8, $src2:r8 \
        | neg $dst:r16, $src2:r16 \
        | neg $dst:r32, $src2:r32 \
        | neg $dst:r64, $src2:r64",
    mcfmt = "w8: EVEX.128.MAP4.W0.ND({dst, src1}) F6 /3(src2) \
        | w16: EVEX.128.66.MAP4.W0.ND({dst, src1}) F7 /3(src2) \
        | w32: EVEX.128.MAP4.W0.ND(dst) F7 /3(src2) \
        | w64: EVEX.128.MAP4.W1.ND(dst) F7 /3(src2)"
)]
#[derive(PartialEq)]
pub struct NegRr {
    pub src1: Option<ValueId>,
    pub src2: ValueId,
    pub enc: EncVariant,
    pub width: OpWidth,
    #[dtype]
    pub dst: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
