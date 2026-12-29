use super::*;

/// `xor`（寄存器、寄存器）
#[mlir::op(
    "x86.xor_evex_rr",
    asmfmt = "{evex} xor $dst:r16, $src2:r16 \
        | {evex} xor $dst:r32, $src2:r32 \
        | {evex} xor $dst:r64, $src2:r64 \
        | {evex} xor $dst:r8, $src2:r8 \
        | {evex} xor $dst:r16, $src2:r16 \
        | {evex} xor $dst:r32, $src2:r32 \
        | {evex} xor $dst:r64, $src2:r64 \
        | {evex} xor $dst:r8, $src2:r8",
    mcfmt = "EVEX.128.66.MAP4.W0 31 /r(src2, {dst, src1}) \
        | EVEX.128.MAP4.W0 31 /r(src2, {dst, src1}) \
        | EVEX.128.MAP4.W1 31 /r(src2, {dst, src1}) \
        | EVEX.128.MAP4.W0 30 /r(src2, {dst, src1}) \
        | EVEX.128.66.MAP4.W0 33 /r({dst, src1}, src2) \
        | EVEX.128.MAP4.W0 33 /r({dst, src1}, src2) \
        | EVEX.128.MAP4.W1 33 /r({dst, src1}, src2) \
        | EVEX.128.MAP4.W0 32 /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct XorEvexRr {
    pub src1: ValueId,
    pub src2: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
