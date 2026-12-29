use super::*;

/// `movsx`（寄存器、寄存器）
#[mlir::op(
    "x86.movsx_rr",
    asmfmt = "movsx $dst:r16, $src2:r8 \
        | movsx $dst:r32, $src2:r16 \
        | movsx $dst:r32, $src2:r8 \
        | movsx $dst:r64, $src2:r16 \
        | movsx $dst:r64, $src2:r8",
    mcfmt = "w16: 66 0F BE /r({dst, src1}, src2) o16 \
        | w32: 0F BF /r(dst, src2) o32 \
        | w32: 0F BE /r(dst, src2) o32 \
        | w64: REX.W 0F BF /r(dst, src2) \
        | w64: REX.W 0F BE /r(dst, src2)"
)]
#[derive(PartialEq)]
pub struct MovsxRr {
    pub src1: Option<ValueId>,
    pub src2: ValueId,
    pub enc: EncVariant,
    pub width: OpWidth,
    #[dtype]
    pub dst: Gpr,
}
