use super::*;

/// `rol`（寄存器）
#[mlir::op(
    "x86.rol_evex_r",
    asmfmt = "{evex} rol $dst:r16 \
        | {evex} rol $dst:r32 \
        | {evex} rol $dst:r64 \
        | {evex} rol $dst:r8",
    mcfmt = "EVEX.128.66.MAP4.W0 D1 /0({dst, src1}) \
        | EVEX.128.MAP4.W0 D1 /0({dst, src1}) \
        | EVEX.128.MAP4.W1 D1 /0({dst, src1}) \
        | EVEX.128.MAP4.W0 D0 /0({dst, src1})"
)]
#[derive(PartialEq)]
pub struct RolEvexR {
    pub src1: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
