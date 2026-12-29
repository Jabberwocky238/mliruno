use super::*;

/// `rcr`（寄存器）
#[mlir::op(
    "x86.rcr_r",
    asmfmt = "rcr $dst:r16 \
        | rcr $dst:r32 \
        | rcr $dst:r64 \
        | rcr $dst:r8",
    mcfmt = "66 D1 /3({dst, src1}) o16 \
        | D1 /3({dst, src1}) o32 \
        | REX.W D1 /3({dst, src1}) \
        | D0 /3({dst, src1})"
)]
#[derive(PartialEq)]
pub struct RcrR {
    pub src1: ValueId,
    pub flags: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
