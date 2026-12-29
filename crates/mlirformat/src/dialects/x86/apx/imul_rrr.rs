use super::*;

/// `imul`（寄存器、寄存器、寄存器）
#[mlir::op(
    "x86.imul_rrr",
    asmfmt = "imul $dst:r16, $src2:r16, $src3:r16 \
        | imul $dst:r32, $src2:r32, $src3:r32 \
        | imul $dst:r64, $src2:r64, $src3:r64",
    mcfmt = "w16: EVEX.128.66.MAP4.W0.ND({dst, src1}) AF /r(src2, src3) \
        | w32: EVEX.128.MAP4.W0.ND(dst) AF /r(src2, src3) \
        | w64: EVEX.128.MAP4.W1.ND(dst) AF /r(src2, src3)"
)]
#[derive(PartialEq)]
pub struct ImulRrr {
    pub src1: Option<ValueId>,
    pub src2: ValueId,
    pub src3: ValueId,
    pub enc: EncVariant,
    pub width: OpWidth,
    #[dtype]
    pub dst: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
