use super::*;

/// `rcl`（寄存器）
#[mlir::op(
    "x86.rcl_evex_r",
    asmfmt = "{evex} rcl $dst:r16 \
        | {evex} rcl $dst:r32 \
        | {evex} rcl $dst:r64 \
        | {evex} rcl $dst:r8",
    mcfmt = "EVEX.128.66.MAP4.W0 D1 /2({dst, src1}) \
        | EVEX.128.MAP4.W0 D1 /2({dst, src1}) \
        | EVEX.128.MAP4.W1 D1 /2({dst, src1}) \
        | EVEX.128.MAP4.W0 D0 /2({dst, src1})"
)]
#[derive(PartialEq)]
pub struct RclEvexR {
    pub src1: ValueId,
    pub flags: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
