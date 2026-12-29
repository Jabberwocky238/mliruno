use super::*;

/// `cmovg`（寄存器、寄存器）
#[mlir::op(
    "x86.cmovg_rr",
    asmfmt = "cmovg $dst:r16, $src2:r16 \
        | cmovg $dst:r32, $src2:r32 \
        | cmovg $dst:r64, $src2:r64",
    mcfmt = "66 0F 4F /r({dst, src1}, src2) o16 \
        | 0F 4F /r({dst, src1}, src2) o32 \
        | REX.W 0F 4F /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct CmovgRr {
    pub src1: ValueId,
    pub src2: ValueId,
    pub flags: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
}
