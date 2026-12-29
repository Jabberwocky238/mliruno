use super::*;

/// `rol`（寄存器、写死的操作数）
#[mlir::op(
    "x86.rol_evex_rf",
    asmfmt = "{evex} rol $dst:r16, <cl> \
        | {evex} rol $dst:r32, <cl> \
        | {evex} rol $dst:r64, <cl> \
        | {evex} rol $dst:r8, <cl>",
    mcfmt = "EVEX.128.66.MAP4.W0 D3 /0({dst, src1}) \
        | EVEX.128.MAP4.W0 D3 /0({dst, src1}) \
        | EVEX.128.MAP4.W1 D3 /0({dst, src1}) \
        | EVEX.128.MAP4.W0 D2 /0({dst, src1})"
)]
#[derive(PartialEq)]
pub struct RolEvexRf {
    pub src1: ValueId,
    pub cl: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
