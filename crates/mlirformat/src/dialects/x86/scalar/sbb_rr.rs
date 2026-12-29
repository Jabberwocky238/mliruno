use super::*;

/// `sbb`（寄存器、寄存器）
#[mlir::op(
    "x86.sbb_rr",
    asmfmt = "sbb $dst:r16, $src2:r16 \
        | lock sbb $dst:r16, $src2:r16 \
        | sbb $dst:r32, $src2:r32 \
        | lock sbb $dst:r32, $src2:r32 \
        | sbb $dst:r64, $src2:r64 \
        | lock sbb $dst:r64, $src2:r64 \
        | sbb $dst:r8, $src2:r8 \
        | lock sbb $dst:r8, $src2:r8 \
        | sbb $dst:r16, $src2:r16 \
        | sbb $dst:r32, $src2:r32 \
        | sbb $dst:r64, $src2:r64 \
        | sbb $dst:r8, $src2:r8",
    mcfmt = "66 19 /r(src2, {dst, src1}) o16 \
        | F0 66 19 /r(src2, {dst, src1}) o16 \
        | 19 /r(src2, {dst, src1}) o32 \
        | F0 19 /r(src2, {dst, src1}) o32 \
        | REX.W 19 /r(src2, {dst, src1}) \
        | F0 REX.W 19 /r(src2, {dst, src1}) \
        | 18 /r(src2, {dst, src1}) \
        | F0 18 /r(src2, {dst, src1}) \
        | 66 1B /r({dst, src1}, src2) o16 \
        | 1B /r({dst, src1}, src2) o32 \
        | REX.W 1B /r({dst, src1}, src2) \
        | 1A /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct SbbRr {
    pub src1: ValueId,
    pub src2: ValueId,
    pub flags: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
