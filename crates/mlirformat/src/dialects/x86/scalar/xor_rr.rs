use super::*;

/// `xor`（寄存器、寄存器）
#[mlir::op(
    "x86.xor_rr",
    asmfmt = "xor $dst:r16, $src2:r16 \
        | lock xor $dst:r16, $src2:r16 \
        | xor $dst:r32, $src2:r32 \
        | lock xor $dst:r32, $src2:r32 \
        | xor $dst:r64, $src2:r64 \
        | lock xor $dst:r64, $src2:r64 \
        | xor $dst:r8, $src2:r8 \
        | lock xor $dst:r8, $src2:r8 \
        | xor $dst:r16, $src2:r16 \
        | xor $dst:r32, $src2:r32 \
        | xor $dst:r64, $src2:r64 \
        | xor $dst:r8, $src2:r8",
    mcfmt = "66 31 /r(src2, {dst, src1}) o16 \
        | F0 66 31 /r(src2, {dst, src1}) o16 \
        | 31 /r(src2, {dst, src1}) o32 \
        | F0 31 /r(src2, {dst, src1}) o32 \
        | REX.W 31 /r(src2, {dst, src1}) \
        | F0 REX.W 31 /r(src2, {dst, src1}) \
        | 30 /r(src2, {dst, src1}) \
        | F0 30 /r(src2, {dst, src1}) \
        | 66 33 /r({dst, src1}, src2) o16 \
        | 33 /r({dst, src1}, src2) o32 \
        | REX.W 33 /r({dst, src1}, src2) \
        | 32 /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct XorRr {
    pub src1: ValueId,
    pub src2: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
