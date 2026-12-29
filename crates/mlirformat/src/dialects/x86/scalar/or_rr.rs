use super::*;

/// `or`（寄存器、寄存器）
#[mlir::op(
    "x86.or_rr",
    asmfmt = "or $dst:r16, $src2:r16 \
        | lock or $dst:r16, $src2:r16 \
        | or $dst:r32, $src2:r32 \
        | lock or $dst:r32, $src2:r32 \
        | or $dst:r64, $src2:r64 \
        | lock or $dst:r64, $src2:r64 \
        | or $dst:r8, $src2:r8 \
        | lock or $dst:r8, $src2:r8 \
        | or $dst:r16, $src2:r16 \
        | or $dst:r32, $src2:r32 \
        | or $dst:r64, $src2:r64 \
        | or $dst:r8, $src2:r8",
    mcfmt = "66 09 /r(src2, {dst, src1}) o16 \
        | F0 66 09 /r(src2, {dst, src1}) o16 \
        | 09 /r(src2, {dst, src1}) o32 \
        | F0 09 /r(src2, {dst, src1}) o32 \
        | REX.W 09 /r(src2, {dst, src1}) \
        | F0 REX.W 09 /r(src2, {dst, src1}) \
        | 08 /r(src2, {dst, src1}) \
        | F0 08 /r(src2, {dst, src1}) \
        | 66 0B /r({dst, src1}, src2) o16 \
        | 0B /r({dst, src1}, src2) o32 \
        | REX.W 0B /r({dst, src1}, src2) \
        | 0A /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct OrRr {
    pub src1: ValueId,
    pub src2: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
