use super::*;

/// `sar`（寄存器、写死的操作数）
#[mlir::op(
    "x86.sar_evex_rf",
    asmfmt = "{evex} sar $dst:r16, <cl> \
        | {evex} sar $dst:r32, <cl> \
        | {evex} sar $dst:r64, <cl> \
        | {evex} sar $dst:r8, <cl>",
    mcfmt = "EVEX.128.66.MAP4.W0 D3 /7({dst, src1}) \
        | EVEX.128.MAP4.W0 D3 /7({dst, src1}) \
        | EVEX.128.MAP4.W1 D3 /7({dst, src1}) \
        | EVEX.128.MAP4.W0 D2 /7({dst, src1})"
)]
#[derive(PartialEq)]
pub struct SarEvexRf {
    pub src1: ValueId,
    pub cl: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
