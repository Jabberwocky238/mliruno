use super::*;

/// `inc`（寄存器、寄存器）
#[mlir::op(
    "x86.inc_rr",
    asmfmt = "inc $dst:r8, $src2:r8 \
        | inc $dst:r16, $src2:r16 \
        | inc $dst:r32, $src2:r32 \
        | inc $dst:r64, $src2:r64",
    mcfmt = "w8: EVEX.128.MAP4.W0.ND({dst, src1}) FE /0(src2) \
        | w16: EVEX.128.66.MAP4.W0.ND({dst, src1}) FF /0(src2) \
        | w32: EVEX.128.MAP4.W0.ND(dst) FF /0(src2) \
        | w64: EVEX.128.MAP4.W1.ND(dst) FF /0(src2)"
)]
#[derive(PartialEq)]
pub struct IncRr {
    pub src1: Option<ValueId>,
    pub src2: ValueId,
    pub enc: EncVariant,
    pub width: OpWidth,
    #[dtype]
    pub dst: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
