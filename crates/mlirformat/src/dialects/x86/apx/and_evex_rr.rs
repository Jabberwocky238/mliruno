use super::*;

/// `and`（寄存器、寄存器）
#[mlir::op(
    "x86.and_evex_rr",
    asmfmt = "{evex} and $dst:r16, $src2:r16 \
        | {evex} and $dst:r32, $src2:r32 \
        | {evex} and $dst:r64, $src2:r64 \
        | {evex} and $dst:r8, $src2:r8 \
        | {evex} and $dst:r16, $src2:r16 \
        | {evex} and $dst:r32, $src2:r32 \
        | {evex} and $dst:r64, $src2:r64 \
        | {evex} and $dst:r8, $src2:r8",
    mcfmt = "EVEX.128.66.MAP4.W0 21 /r(src2, {dst, src1}) \
        | EVEX.128.MAP4.W0 21 /r(src2, {dst, src1}) \
        | EVEX.128.MAP4.W1 21 /r(src2, {dst, src1}) \
        | EVEX.128.MAP4.W0 20 /r(src2, {dst, src1}) \
        | EVEX.128.66.MAP4.W0 23 /r({dst, src1}, src2) \
        | EVEX.128.MAP4.W0 23 /r({dst, src1}, src2) \
        | EVEX.128.MAP4.W1 23 /r({dst, src1}, src2) \
        | EVEX.128.MAP4.W0 22 /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct AndEvexRr {
    pub src1: ValueId,
    pub src2: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
