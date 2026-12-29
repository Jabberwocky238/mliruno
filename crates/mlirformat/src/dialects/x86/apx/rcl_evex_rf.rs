use super::*;

/// `rcl`（寄存器、写死的操作数）
#[mlir::op(
    "x86.rcl_evex_rf",
    asmfmt = "{evex} rcl $dst:r16, <cl> \
        | {evex} rcl $dst:r32, <cl> \
        | {evex} rcl $dst:r64, <cl> \
        | {evex} rcl $dst:r8, <cl>",
    mcfmt = "EVEX.128.66.MAP4.W0 D3 /2({dst, src1}) \
        | EVEX.128.MAP4.W0 D3 /2({dst, src1}) \
        | EVEX.128.MAP4.W1 D3 /2({dst, src1}) \
        | EVEX.128.MAP4.W0 D2 /2({dst, src1})"
)]
#[derive(PartialEq)]
pub struct RclEvexRf {
    pub src1: ValueId,
    pub cl: ValueId,
    pub flags: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
