use super::*;

/// `imul`（寄存器、寄存器）
#[mlir::op(
    "x86.imul_rr",
    asmfmt = "imul $dst:r16, $src2:r16 \
        | imul $dst:r32, $src2:r32 \
        | imul $dst:r64, $src2:r64",
    mcfmt = "66 0F AF /r({dst, src1}, src2) o16 \
        | 0F AF /r({dst, src1}, src2) o32 \
        | REX.W 0F AF /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct ImulRr {
    pub src1: ValueId,
    pub src2: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
