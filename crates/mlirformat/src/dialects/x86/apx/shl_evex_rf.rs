use super::*;

/// `shl`（寄存器、写死的操作数）
#[mlir::op(
    "x86.shl_evex_rf",
    asmfmt = "{evex} shl $dst:r16, <cl> \
        | {evex} shl $dst:r32, <cl> \
        | {evex} shl $dst:r64, <cl> \
        | {evex} shl $dst:r8, <cl>",
    mcfmt = "EVEX.128.66.MAP4.W0 D3 /4({dst, src1}) \
        | EVEX.128.MAP4.W0 D3 /4({dst, src1}) \
        | EVEX.128.MAP4.W1 D3 /4({dst, src1}) \
        | EVEX.128.MAP4.W0 D2 /4({dst, src1})"
)]
#[derive(PartialEq)]
pub struct ShlEvexRf {
    pub src1: ValueId,
    pub cl: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
