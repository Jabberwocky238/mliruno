use super::*;

/// `mulx`（寄存器、寄存器、寄存器）
#[mlir::op(
    "x86.mulx_rrr",
    asmfmt = "mulx $dst:r32, $dst2:r32, $src3:r32 \
        | mulx $dst:r32, $dst2:r32, $src3:r32 \
        | mulx $dst:r64, $dst2:r64, $src3:r64 \
        | mulx $dst:r64, $dst2:r64, $src3:r64",
    mcfmt = "w32: VEX.128.F2.0F38.W0(dst2) F6 /r(dst, src3) rdx=edx \
        | w32: EVEX.128.F2.0F38.W0(dst2) F6 /r(dst, src3) rdx=edx \
        | w64: VEX.128.F2.0F38.W1(dst2) F6 /r(dst, src3) rdx=rdx \
        | w64: EVEX.128.F2.0F38.W1(dst2) F6 /r(dst, src3) rdx=rdx"
)]
#[derive(PartialEq)]
pub struct MulxRrr {
    pub src3: ValueId,
    pub rdx: ValueId,
    pub enc: EncVariant,
    pub width: OpWidth,
    #[dtype]
    pub dst: Gpr,
    #[dtype]
    pub dst2: Gpr,
}
