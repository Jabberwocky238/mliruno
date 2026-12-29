use super::*;

/// `ror`（寄存器、立即数）
#[mlir::op(
    "x86.ror_ri",
    asmfmt = "ror $dst:r16, $imm:imm8 \
        | ror $dst:r32, $imm:imm8 \
        | ror $dst:r64, $imm:imm8 \
        | ror $dst:r8, $imm:imm8",
    mcfmt = "66 C1 /1({dst, src1}) ib(imm) o16 \
        | C1 /1({dst, src1}) ib(imm) o32 \
        | REX.W C1 /1({dst, src1}) ib(imm) \
        | C0 /1({dst, src1}) ib(imm)"
)]
#[derive(PartialEq)]
pub struct RorRi {
    pub src1: ValueId,
    pub imm: i64,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
