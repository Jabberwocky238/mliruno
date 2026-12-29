use super::*;

/// `cmovle`（寄存器、寄存器）
#[mlir::op(
    "x86.cmovle_rr",
    asmfmt = "cmovle $dst:r16, $src2:r16 \
        | cmovle $dst:r32, $src2:r32 \
        | cmovle $dst:r64, $src2:r64",
    mcfmt = "66 0F 4E /r({dst, src1}, src2) o16 \
        | 0F 4E /r({dst, src1}, src2) o32 \
        | REX.W 0F 4E /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct CmovleRr {
    pub src1: ValueId,
    pub src2: ValueId,
    pub flags: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
}
