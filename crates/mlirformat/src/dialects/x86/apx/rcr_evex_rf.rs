use super::*;

/// `rcr`（寄存器、写死的操作数）
#[mlir::op(
    "x86.rcr_evex_rf",
    asmfmt = "{evex} rcr $dst:r16, <cl> \
        | {evex} rcr $dst:r32, <cl> \
        | {evex} rcr $dst:r64, <cl> \
        | {evex} rcr $dst:r8, <cl>",
    mcfmt = "EVEX.128.66.MAP4.W0 D3 /3({dst, src1}) \
        | EVEX.128.MAP4.W0 D3 /3({dst, src1}) \
        | EVEX.128.MAP4.W1 D3 /3({dst, src1}) \
        | EVEX.128.MAP4.W0 D2 /3({dst, src1})"
)]
#[derive(PartialEq)]
pub struct RcrEvexRf {
    pub src1: ValueId,
    pub cl: ValueId,
    pub flags: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
