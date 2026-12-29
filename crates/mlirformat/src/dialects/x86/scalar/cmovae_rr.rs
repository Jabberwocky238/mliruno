use super::*;

/// `cmovae`（寄存器、寄存器）
#[mlir::op(
    "x86.cmovae_rr",
    asmfmt = "cmovae $dst:r16, $src2:r16 \
        | cmovae $dst:r32, $src2:r32 \
        | cmovae $dst:r64, $src2:r64",
    mcfmt = "66 0F 43 /r({dst, src1}, src2) o16 \
        | 0F 43 /r({dst, src1}, src2) o32 \
        | REX.W 0F 43 /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct CmovaeRr {
    pub src1: ValueId,
    pub src2: ValueId,
    pub flags: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
}
