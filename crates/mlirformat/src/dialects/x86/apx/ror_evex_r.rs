use super::*;

/// `ror`（寄存器）
#[mlir::op(
    "x86.ror_evex_r",
    asmfmt = "{evex} ror $dst:r16 \
        | {evex} ror $dst:r32 \
        | {evex} ror $dst:r64 \
        | {evex} ror $dst:r8",
    mcfmt = "EVEX.128.66.MAP4.W0 D1 /1({dst, src1}) \
        | EVEX.128.MAP4.W0 D1 /1({dst, src1}) \
        | EVEX.128.MAP4.W1 D1 /1({dst, src1}) \
        | EVEX.128.MAP4.W0 D0 /1({dst, src1})"
)]
#[derive(PartialEq)]
pub struct RorEvexR {
    pub src1: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
