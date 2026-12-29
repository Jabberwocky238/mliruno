use super::*;

/// `xchg`（寄存器、寄存器）
#[mlir::op(
    "x86.xchg_rr",
    asmfmt = "xchg $dst:r16, $dst2:r16 \
        | xchg $dst:r32, $dst2:r32 \
        | xchg $dst:r64, $dst2:r64 \
        | xchg $dst:r8, $dst2:r8",
    mcfmt = "66 87 /r({dst, src1}, {dst2, src2}) o16 \
        | 87 /r({dst, src1}, {dst2, src2}) o32 \
        | REX.W 87 /r({dst, src1}, {dst2, src2}) \
        | 86 /r({dst, src1}, {dst2, src2})"
)]
#[derive(PartialEq)]
pub struct XchgRr {
    pub src1: ValueId,
    pub src2: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
    #[dtype]
    pub dst2: Gpr,
}
