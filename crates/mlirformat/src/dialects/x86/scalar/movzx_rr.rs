use super::*;

/// `movzx`（寄存器、寄存器）
#[mlir::op(
    "x86.movzx_rr",
    asmfmt = "movzx $dst:r16, $src2:r8 \
        | movzx $dst:r32, $src2:r16 \
        | movzx $dst:r32, $src2:r8 \
        | movzx $dst:r64, $src2:r16 \
        | movzx $dst:r64, $src2:r8",
    mcfmt = "w16: 66 0F B6 /r({dst, src1}, src2) o16 \
        | w32: 0F B7 /r(dst, src2) o32 \
        | w32: 0F B6 /r(dst, src2) o32 \
        | w64: REX.W 0F B7 /r(dst, src2) \
        | w64: REX.W 0F B6 /r(dst, src2)"
)]
#[derive(PartialEq)]
pub struct MovzxRr {
    pub src1: Option<ValueId>,
    pub src2: ValueId,
    pub enc: EncVariant,
    pub width: OpWidth,
    #[dtype]
    pub dst: Gpr,
}
