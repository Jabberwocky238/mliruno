use super::*;

/// `and`（寄存器、寄存器）
#[mlir::op(
    "x86.and_rr",
    asmfmt = "and $dst:r16, $src2:r16 \
        | lock and $dst:r16, $src2:r16 \
        | and $dst:r32, $src2:r32 \
        | lock and $dst:r32, $src2:r32 \
        | and $dst:r64, $src2:r64 \
        | lock and $dst:r64, $src2:r64 \
        | and $dst:r8, $src2:r8 \
        | lock and $dst:r8, $src2:r8 \
        | and $dst:r16, $src2:r16 \
        | and $dst:r32, $src2:r32 \
        | and $dst:r64, $src2:r64 \
        | and $dst:r8, $src2:r8",
    mcfmt = "66 21 /r(src2, {dst, src1}) o16 \
        | F0 66 21 /r(src2, {dst, src1}) o16 \
        | 21 /r(src2, {dst, src1}) o32 \
        | F0 21 /r(src2, {dst, src1}) o32 \
        | REX.W 21 /r(src2, {dst, src1}) \
        | F0 REX.W 21 /r(src2, {dst, src1}) \
        | 20 /r(src2, {dst, src1}) \
        | F0 20 /r(src2, {dst, src1}) \
        | 66 23 /r({dst, src1}, src2) o16 \
        | 23 /r({dst, src1}, src2) o32 \
        | REX.W 23 /r({dst, src1}, src2) \
        | 22 /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct AndRr {
    pub src1: ValueId,
    pub src2: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
