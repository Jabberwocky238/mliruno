use super::*;

/// `sar`（寄存器）
#[mlir::op(
    "x86.sar_evex_r",
    asmfmt = "{evex} sar $dst:r16 \
        | {evex} sar $dst:r32 \
        | {evex} sar $dst:r64 \
        | {evex} sar $dst:r8",
    mcfmt = "EVEX.128.66.MAP4.W0 D1 /7({dst, src1}) \
        | EVEX.128.MAP4.W0 D1 /7({dst, src1}) \
        | EVEX.128.MAP4.W1 D1 /7({dst, src1}) \
        | EVEX.128.MAP4.W0 D0 /7({dst, src1})"
)]
#[derive(PartialEq)]
pub struct SarEvexR {
    pub src1: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
