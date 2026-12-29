use super::*;

/// `or`（寄存器、寄存器）
#[mlir::op(
    "x86.or_evex_rr",
    asmfmt = "{evex} or $dst:r16, $src2:r16 \
        | {evex} or $dst:r32, $src2:r32 \
        | {evex} or $dst:r64, $src2:r64 \
        | {evex} or $dst:r8, $src2:r8 \
        | {evex} or $dst:r16, $src2:r16 \
        | {evex} or $dst:r32, $src2:r32 \
        | {evex} or $dst:r64, $src2:r64 \
        | {evex} or $dst:r8, $src2:r8",
    mcfmt = "EVEX.128.66.MAP4.W0 09 /r(src2, {dst, src1}) \
        | EVEX.128.MAP4.W0 09 /r(src2, {dst, src1}) \
        | EVEX.128.MAP4.W1 09 /r(src2, {dst, src1}) \
        | EVEX.128.MAP4.W0 08 /r(src2, {dst, src1}) \
        | EVEX.128.66.MAP4.W0 0B /r({dst, src1}, src2) \
        | EVEX.128.MAP4.W0 0B /r({dst, src1}, src2) \
        | EVEX.128.MAP4.W1 0B /r({dst, src1}, src2) \
        | EVEX.128.MAP4.W0 0A /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct OrEvexRr {
    pub src1: ValueId,
    pub src2: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
