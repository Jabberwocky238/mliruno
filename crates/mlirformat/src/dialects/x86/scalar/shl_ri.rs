use super::*;

/// `shl`（寄存器、立即数）
#[mlir::op(
    "x86.shl_ri",
    asmfmt = "shl $dst:r16, $imm:imm8 \
        | shl $dst:r32, $imm:imm8 \
        | shl $dst:r64, $imm:imm8 \
        | shl $dst:r8, $imm:imm8",
    mcfmt = "66 C1 /4({dst, src1}) ib(imm) o16 \
        | C1 /4({dst, src1}) ib(imm) o32 \
        | REX.W C1 /4({dst, src1}) ib(imm) \
        | C0 /4({dst, src1}) ib(imm)"
)]
#[derive(PartialEq)]
pub struct ShlRi {
    pub src1: ValueId,
    pub imm: i64,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
