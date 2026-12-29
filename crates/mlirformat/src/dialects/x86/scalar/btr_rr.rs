use super::*;

/// `btr`（寄存器、寄存器）
#[mlir::op(
    "x86.btr_rr",
    asmfmt = "btr $dst:r16, $src2:r16 \
        | lock btr $dst:r16, $src2:r16 \
        | btr $dst:r32, $src2:r32 \
        | lock btr $dst:r32, $src2:r32 \
        | btr $dst:r64, $src2:r64 \
        | lock btr $dst:r64, $src2:r64",
    mcfmt = "66 0F B3 /r(src2, {dst, src1}) o16 \
        | F0 66 0F B3 /r(src2, {dst, src1}) o16 \
        | 0F B3 /r(src2, {dst, src1}) o32 \
        | F0 0F B3 /r(src2, {dst, src1}) o32 \
        | REX.W 0F B3 /r(src2, {dst, src1}) \
        | F0 REX.W 0F B3 /r(src2, {dst, src1})"
)]
#[derive(PartialEq)]
pub struct BtrRr {
    pub src1: ValueId,
    pub src2: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
