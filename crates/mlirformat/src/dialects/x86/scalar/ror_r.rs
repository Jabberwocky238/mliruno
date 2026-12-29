use super::*;

/// `ror`（寄存器）
#[mlir::op(
    "x86.ror_r",
    asmfmt = "ror $dst:r16 \
        | ror $dst:r32 \
        | ror $dst:r64 \
        | ror $dst:r8",
    mcfmt = "66 D1 /1({dst, src1}) o16 \
        | D1 /1({dst, src1}) o32 \
        | REX.W D1 /1({dst, src1}) \
        | D0 /1({dst, src1})"
)]
#[derive(PartialEq)]
pub struct RorR {
    pub src1: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
