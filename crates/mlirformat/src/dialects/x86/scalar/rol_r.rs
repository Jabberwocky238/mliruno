use super::*;

/// `rol`（寄存器）
#[mlir::op(
    "x86.rol_r",
    asmfmt = "rol $dst:r16 \
        | rol $dst:r32 \
        | rol $dst:r64 \
        | rol $dst:r8",
    mcfmt = "66 D1 /0({dst, src1}) o16 \
        | D1 /0({dst, src1}) o32 \
        | REX.W D1 /0({dst, src1}) \
        | D0 /0({dst, src1})"
)]
#[derive(PartialEq)]
pub struct RolR {
    pub src1: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
