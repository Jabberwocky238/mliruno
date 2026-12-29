use super::*;

/// `shl`（寄存器）
#[mlir::op(
    "x86.shl_evex_r",
    asmfmt = "{evex} shl $dst:r16 \
        | {evex} shl $dst:r32 \
        | {evex} shl $dst:r64 \
        | {evex} shl $dst:r8",
    mcfmt = "EVEX.128.66.MAP4.W0 D1 /4({dst, src1}) \
        | EVEX.128.MAP4.W0 D1 /4({dst, src1}) \
        | EVEX.128.MAP4.W1 D1 /4({dst, src1}) \
        | EVEX.128.MAP4.W0 D0 /4({dst, src1})"
)]
#[derive(PartialEq)]
pub struct ShlEvexR {
    pub src1: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
