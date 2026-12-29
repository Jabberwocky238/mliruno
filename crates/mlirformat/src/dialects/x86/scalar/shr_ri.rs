use super::*;

/// `shr`（寄存器、立即数）
#[mlir::op(
    "x86.shr_ri",
    asmfmt = "shr $dst:r16, $imm:imm8 \
        | shr $dst:r32, $imm:imm8 \
        | shr $dst:r64, $imm:imm8 \
        | shr $dst:r8, $imm:imm8",
    mcfmt = "66 C1 /5({dst, src1}) ib(imm) o16 \
        | C1 /5({dst, src1}) ib(imm) o32 \
        | REX.W C1 /5({dst, src1}) ib(imm) \
        | C0 /5({dst, src1}) ib(imm)"
)]
#[derive(PartialEq)]
pub struct ShrRi {
    pub src1: ValueId,
    pub imm: i64,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
