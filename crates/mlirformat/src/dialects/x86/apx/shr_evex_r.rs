use super::*;

/// `shr`（寄存器）
#[mlir::op(
    "x86.shr_evex_r",
    asmfmt = "{evex} shr $dst:r16 \
        | {evex} shr $dst:r32 \
        | {evex} shr $dst:r64 \
        | {evex} shr $dst:r8",
    mcfmt = "EVEX.128.66.MAP4.W0 D1 /5({dst, src1}) \
        | EVEX.128.MAP4.W0 D1 /5({dst, src1}) \
        | EVEX.128.MAP4.W1 D1 /5({dst, src1}) \
        | EVEX.128.MAP4.W0 D0 /5({dst, src1})"
)]
#[derive(PartialEq)]
pub struct ShrEvexR {
    pub src1: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
