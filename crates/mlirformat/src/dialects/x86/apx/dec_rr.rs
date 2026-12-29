use super::*;

/// `dec`（寄存器、寄存器）
#[mlir::op(
    "x86.dec_rr",
    asmfmt = "dec $dst:r8, $src2:r8 \
        | dec $dst:r16, $src2:r16 \
        | dec $dst:r32, $src2:r32 \
        | dec $dst:r64, $src2:r64",
    mcfmt = "w8: EVEX.128.MAP4.W0.ND({dst, src1}) FE /1(src2) \
        | w16: EVEX.128.66.MAP4.W0.ND({dst, src1}) FF /1(src2) \
        | w32: EVEX.128.MAP4.W0.ND(dst) FF /1(src2) \
        | w64: EVEX.128.MAP4.W1.ND(dst) FF /1(src2)"
)]
#[derive(PartialEq)]
pub struct DecRr {
    pub src1: Option<ValueId>,
    pub src2: ValueId,
    pub enc: EncVariant,
    pub width: OpWidth,
    #[dtype]
    pub dst: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
