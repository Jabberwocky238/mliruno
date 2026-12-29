use super::*;

/// `rol`（寄存器、写死的操作数）
#[mlir::op(
    "x86.rol_rf",
    asmfmt = "rol $dst:r16, <cl> \
        | rol $dst:r32, <cl> \
        | rol $dst:r64, <cl> \
        | rol $dst:r8, <cl>",
    mcfmt = "66 D3 /0({dst, src1}) o16 \
        | D3 /0({dst, src1}) o32 \
        | REX.W D3 /0({dst, src1}) \
        | D2 /0({dst, src1})"
)]
#[derive(PartialEq)]
pub struct RolRf {
    pub src1: ValueId,
    pub cl: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
