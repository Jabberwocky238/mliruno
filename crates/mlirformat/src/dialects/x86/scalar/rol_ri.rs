use super::*;

/// `rol`（寄存器、立即数）
#[mlir::op(
    "x86.rol_ri",
    asmfmt = "rol $dst:r16, $imm:imm8 \
        | rol $dst:r32, $imm:imm8 \
        | rol $dst:r64, $imm:imm8 \
        | rol $dst:r8, $imm:imm8",
    mcfmt = "66 C1 /0({dst, src1}) ib(imm) o16 \
        | C1 /0({dst, src1}) ib(imm) o32 \
        | REX.W C1 /0({dst, src1}) ib(imm) \
        | C0 /0({dst, src1}) ib(imm)"
)]
#[derive(PartialEq)]
pub struct RolRi {
    pub src1: ValueId,
    pub imm: i64,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
