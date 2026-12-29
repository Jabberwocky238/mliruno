use super::*;

/// `ror`（寄存器、寄存器）
#[mlir::op(
    "x86.ror_rr",
    asmfmt = "ror $dst:r16, $src2:r16 \
        | ror $dst:r32, $src2:r32 \
        | ror $dst:r64, $src2:r64",
    mcfmt = "w16: EVEX.128.66.MAP4.W0.ND({dst, src1}) D1 /1(src2) \
        | w32: EVEX.128.MAP4.W0.ND(dst) D1 /1(src2) \
        | w64: EVEX.128.MAP4.W1.ND(dst) D1 /1(src2)"
)]
#[derive(PartialEq)]
pub struct RorRr {
    pub src1: Option<ValueId>,
    pub src2: ValueId,
    pub enc: EncVariant,
    pub width: OpWidth,
    #[dtype]
    pub dst: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
