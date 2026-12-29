use super::*;

/// `ror`（寄存器、写死的操作数）
#[mlir::op(
    "x86.ror_evex_rf",
    asmfmt = "{evex} ror $dst:r16, <cl> \
        | {evex} ror $dst:r32, <cl> \
        | {evex} ror $dst:r64, <cl> \
        | {evex} ror $dst:r8, <cl>",
    mcfmt = "EVEX.128.66.MAP4.W0 D3 /1({dst, src1}) \
        | EVEX.128.MAP4.W0 D3 /1({dst, src1}) \
        | EVEX.128.MAP4.W1 D3 /1({dst, src1}) \
        | EVEX.128.MAP4.W0 D2 /1({dst, src1})"
)]
#[derive(PartialEq)]
pub struct RorEvexRf {
    pub src1: ValueId,
    pub cl: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
