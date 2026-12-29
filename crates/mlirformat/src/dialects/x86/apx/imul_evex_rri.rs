use super::*;

/// `imul`（寄存器、寄存器、立即数）
#[mlir::op(
    "x86.imul_evex_rri",
    asmfmt = "{evex} imul $dst:r16, $src2:r16, $imm:imm16 \
        | {evex} imul $dst:r16, $src2:r16, $imm:imm16 \
        | {evex} imul $dst:r32, $src2:r32, $imm:imm32 \
        | {evex} imul $dst:r32, $src2:r32, $imm:imm32 \
        | {evex} imul $dst:r64, $src2:r64, $imm:imm64 \
        | {evex} imul $dst:r64, $src2:r64, $imm:imm64",
    mcfmt = "w16: EVEX.128.66.MAP4.W0 6B /r({dst, src1}, src2) ib(imm) \
        | w16: EVEX.128.66.MAP4.W0 69 /r({dst, src1}, src2) iw(imm) \
        | w32: EVEX.128.MAP4.W0 6B /r(dst, src2) ib(imm) \
        | w32: EVEX.128.MAP4.W0 69 /r(dst, src2) id(imm) \
        | w64: EVEX.128.MAP4.W1 69 /r(dst, src2) id(imm) \
        | w64: EVEX.128.MAP4.W1 6B /r(dst, src2) ib(imm)"
)]
#[derive(PartialEq)]
pub struct ImulEvexRri {
    pub src1: Option<ValueId>,
    pub src2: ValueId,
    pub imm: i64,
    pub enc: EncVariant,
    pub width: OpWidth,
    #[dtype]
    pub dst: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
