use super::*;

/// `sub`（寄存器、寄存器）
#[mlir::op(
    "x86.sub_rr",
    asmfmt = "sub $dst:r16, $src2:r16 \
        | lock sub $dst:r16, $src2:r16 \
        | sub $dst:r32, $src2:r32 \
        | lock sub $dst:r32, $src2:r32 \
        | sub $dst:r64, $src2:r64 \
        | lock sub $dst:r64, $src2:r64 \
        | sub $dst:r8, $src2:r8 \
        | lock sub $dst:r8, $src2:r8 \
        | sub $dst:r16, $src2:r16 \
        | sub $dst:r32, $src2:r32 \
        | sub $dst:r64, $src2:r64 \
        | sub $dst:r8, $src2:r8",
    mcfmt = "66 29 /r(src2, {dst, src1}) o16 \
        | F0 66 29 /r(src2, {dst, src1}) o16 \
        | 29 /r(src2, {dst, src1}) o32 \
        | F0 29 /r(src2, {dst, src1}) o32 \
        | REX.W 29 /r(src2, {dst, src1}) \
        | F0 REX.W 29 /r(src2, {dst, src1}) \
        | 28 /r(src2, {dst, src1}) \
        | F0 28 /r(src2, {dst, src1}) \
        | 66 2B /r({dst, src1}, src2) o16 \
        | 2B /r({dst, src1}, src2) o32 \
        | REX.W 2B /r({dst, src1}, src2) \
        | 2A /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct SubRr {
    pub src1: ValueId,
    pub src2: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
