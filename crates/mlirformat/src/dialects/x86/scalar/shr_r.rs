use super::*;

/// `shr`（寄存器）
#[mlir::op(
    "x86.shr_r",
    asmfmt = "shr $dst:r16 \
        | shr $dst:r32 \
        | shr $dst:r64 \
        | shr $dst:r8",
    mcfmt = "66 D1 /5({dst, src1}) o16 \
        | D1 /5({dst, src1}) o32 \
        | REX.W D1 /5({dst, src1}) \
        | D0 /5({dst, src1})"
)]
#[derive(PartialEq)]
pub struct ShrR {
    pub src1: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
