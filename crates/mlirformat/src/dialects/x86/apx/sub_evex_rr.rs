use super::*;

/// `sub`（寄存器、寄存器）
#[mlir::op(
    "x86.sub_evex_rr",
    asmfmt = "{evex} sub $dst:r16, $src2:r16 \
        | {evex} sub $dst:r32, $src2:r32 \
        | {evex} sub $dst:r64, $src2:r64 \
        | {evex} sub $dst:r8, $src2:r8 \
        | {evex} sub $dst:r16, $src2:r16 \
        | {evex} sub $dst:r32, $src2:r32 \
        | {evex} sub $dst:r64, $src2:r64 \
        | {evex} sub $dst:r8, $src2:r8",
    mcfmt = "EVEX.128.66.MAP4.W0 29 /r(src2, {dst, src1}) \
        | EVEX.128.MAP4.W0 29 /r(src2, {dst, src1}) \
        | EVEX.128.MAP4.W1 29 /r(src2, {dst, src1}) \
        | EVEX.128.MAP4.W0 28 /r(src2, {dst, src1}) \
        | EVEX.128.66.MAP4.W0 2B /r({dst, src1}, src2) \
        | EVEX.128.MAP4.W0 2B /r({dst, src1}, src2) \
        | EVEX.128.MAP4.W1 2B /r({dst, src1}, src2) \
        | EVEX.128.MAP4.W0 2A /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct SubEvexRr {
    pub src1: ValueId,
    pub src2: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
