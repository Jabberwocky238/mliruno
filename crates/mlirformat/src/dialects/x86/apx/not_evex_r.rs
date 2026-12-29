use super::*;

/// `not`（寄存器）
#[mlir::op(
    "x86.not_evex_r",
    asmfmt = "{evex} not $dst:r16 \
        | {evex} not $dst:r32 \
        | {evex} not $dst:r64 \
        | {evex} not $dst:r8",
    mcfmt = "EVEX.128.66.MAP4.W0 F7 /2({dst, src1}) \
        | EVEX.128.MAP4.W0 F7 /2({dst, src1}) \
        | EVEX.128.MAP4.W1 F7 /2({dst, src1}) \
        | EVEX.128.MAP4.W0 F6 /2({dst, src1})"
)]
#[derive(PartialEq)]
pub struct NotEvexR {
    pub src1: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
}
