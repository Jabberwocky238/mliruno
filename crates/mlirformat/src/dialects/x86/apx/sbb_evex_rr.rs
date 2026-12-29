use super::*;

/// `sbb`（寄存器、寄存器）
#[mlir::op(
    "x86.sbb_evex_rr",
    asmfmt = "{evex} sbb $dst:r16, $src2:r16 \
        | {evex} sbb $dst:r32, $src2:r32 \
        | {evex} sbb $dst:r64, $src2:r64 \
        | {evex} sbb $dst:r8, $src2:r8 \
        | {evex} sbb $dst:r16, $src2:r16 \
        | {evex} sbb $dst:r32, $src2:r32 \
        | {evex} sbb $dst:r64, $src2:r64 \
        | {evex} sbb $dst:r8, $src2:r8",
    mcfmt = "EVEX.128.66.MAP4.W0 19 /r(src2, {dst, src1}) \
        | EVEX.128.MAP4.W0 19 /r(src2, {dst, src1}) \
        | EVEX.128.MAP4.W1 19 /r(src2, {dst, src1}) \
        | EVEX.128.MAP4.W0 18 /r(src2, {dst, src1}) \
        | EVEX.128.66.MAP4.W0 1B /r({dst, src1}, src2) \
        | EVEX.128.MAP4.W0 1B /r({dst, src1}, src2) \
        | EVEX.128.MAP4.W1 1B /r({dst, src1}, src2) \
        | EVEX.128.MAP4.W0 1A /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct SbbEvexRr {
    pub src1: ValueId,
    pub src2: ValueId,
    pub flags: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
