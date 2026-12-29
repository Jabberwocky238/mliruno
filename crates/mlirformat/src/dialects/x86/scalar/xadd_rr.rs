use super::*;

/// `xadd`（寄存器、寄存器）
#[mlir::op(
    "x86.xadd_rr",
    asmfmt = "xadd $dst:r16, $dst2:r16 \
        | lock xadd $dst:r16, $dst2:r16 \
        | xadd $dst:r32, $dst2:r32 \
        | lock xadd $dst:r32, $dst2:r32 \
        | xadd $dst:r64, $dst2:r64 \
        | lock xadd $dst:r64, $dst2:r64 \
        | xadd $dst:r8, $dst2:r8 \
        | lock xadd $dst:r8, $dst2:r8",
    mcfmt = "66 0F C1 /r({dst2, src2}, {dst, src1}) o16 \
        | F0 66 0F C1 /r({dst2, src2}, {dst, src1}) o16 \
        | 0F C1 /r({dst2, src2}, {dst, src1}) o32 \
        | F0 0F C1 /r({dst2, src2}, {dst, src1}) o32 \
        | REX.W 0F C1 /r({dst2, src2}, {dst, src1}) \
        | F0 REX.W 0F C1 /r({dst2, src2}, {dst, src1}) \
        | 0F C0 /r({dst2, src2}, {dst, src1}) \
        | F0 0F C0 /r({dst2, src2}, {dst, src1})"
)]
#[derive(PartialEq)]
pub struct XaddRr {
    pub src1: ValueId,
    pub src2: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
    #[dtype]
    pub dst2: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
