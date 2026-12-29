use super::*;

/// `add`（寄存器、寄存器）
#[mlir::op(
    "x86.add_rr",
    asmfmt = "add $dst:r16, $src2:r16 \
        | lock add $dst:r16, $src2:r16 \
        | add $dst:r32, $src2:r32 \
        | lock add $dst:r32, $src2:r32 \
        | add $dst:r64, $src2:r64 \
        | lock add $dst:r64, $src2:r64 \
        | add $dst:r8, $src2:r8 \
        | lock add $dst:r8, $src2:r8 \
        | add $dst:r16, $src2:r16 \
        | add $dst:r32, $src2:r32 \
        | add $dst:r64, $src2:r64 \
        | add $dst:r8, $src2:r8",
    mcfmt = "66 01 /r(src2, {dst, src1}) o16 \
        | F0 66 01 /r(src2, {dst, src1}) o16 \
        | 01 /r(src2, {dst, src1}) o32 \
        | F0 01 /r(src2, {dst, src1}) o32 \
        | REX.W 01 /r(src2, {dst, src1}) \
        | F0 REX.W 01 /r(src2, {dst, src1}) \
        | 00 /r(src2, {dst, src1}) \
        | F0 00 /r(src2, {dst, src1}) \
        | 66 03 /r({dst, src1}, src2) o16 \
        | 03 /r({dst, src1}, src2) o32 \
        | REX.W 03 /r({dst, src1}, src2) \
        | 02 /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct AddRr {
    pub src1: ValueId,
    pub src2: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
