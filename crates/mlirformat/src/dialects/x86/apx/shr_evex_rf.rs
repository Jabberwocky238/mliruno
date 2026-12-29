use super::*;

/// `shr`（寄存器、写死的操作数）
#[mlir::op(
    "x86.shr_evex_rf",
    asmfmt = "{evex} shr $dst:r16, <cl> \
        | {evex} shr $dst:r32, <cl> \
        | {evex} shr $dst:r64, <cl> \
        | {evex} shr $dst:r8, <cl>",
    mcfmt = "EVEX.128.66.MAP4.W0 D3 /5({dst, src1}) \
        | EVEX.128.MAP4.W0 D3 /5({dst, src1}) \
        | EVEX.128.MAP4.W1 D3 /5({dst, src1}) \
        | EVEX.128.MAP4.W0 D2 /5({dst, src1})"
)]
#[derive(PartialEq)]
pub struct ShrEvexRf {
    pub src1: ValueId,
    pub cl: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
