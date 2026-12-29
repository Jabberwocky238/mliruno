use super::*;

/// `imul`（寄存器、寄存器）
#[mlir::op(
    "x86.imul_evex_rr",
    asmfmt = "{evex} imul $dst:r16, $src2:r16 \
        | {evex} imul $dst:r32, $src2:r32 \
        | {evex} imul $dst:r64, $src2:r64",
    mcfmt = "EVEX.128.66.MAP4.W0 AF /r({dst, src1}, src2) \
        | EVEX.128.MAP4.W0 AF /r({dst, src1}, src2) \
        | EVEX.128.MAP4.W1 AF /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct ImulEvexRr {
    pub src1: ValueId,
    pub src2: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
