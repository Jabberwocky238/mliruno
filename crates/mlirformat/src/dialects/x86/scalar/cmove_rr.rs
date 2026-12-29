use super::*;

/// `cmove`（寄存器、寄存器）
#[mlir::op(
    "x86.cmove_rr",
    asmfmt = "cmove $dst:r16, $src2:r16 \
        | cmove $dst:r32, $src2:r32 \
        | cmove $dst:r64, $src2:r64",
    mcfmt = "66 0F 44 /r({dst, src1}, src2) o16 \
        | 0F 44 /r({dst, src1}, src2) o32 \
        | REX.W 0F 44 /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct CmoveRr {
    pub src1: ValueId,
    pub src2: ValueId,
    pub flags: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
}
