use super::*;

/// `cmovp`（寄存器、寄存器）
#[mlir::op(
    "x86.cmovp_rr",
    asmfmt = "cmovp $dst:r16, $src2:r16 \
        | cmovp $dst:r32, $src2:r32 \
        | cmovp $dst:r64, $src2:r64",
    mcfmt = "66 0F 4A /r({dst, src1}, src2) o16 \
        | 0F 4A /r({dst, src1}, src2) o32 \
        | REX.W 0F 4A /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct CmovpRr {
    pub src1: ValueId,
    pub src2: ValueId,
    pub flags: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
}
