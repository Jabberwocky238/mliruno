use super::*;

/// `rcr`（寄存器、立即数）
#[mlir::op(
    "x86.rcr_ri",
    asmfmt = "rcr $dst:r16, $imm:imm8 \
        | rcr $dst:r32, $imm:imm8 \
        | rcr $dst:r64, $imm:imm8 \
        | rcr $dst:r8, $imm:imm8",
    mcfmt = "66 C1 /3({dst, src1}) ib(imm) o16 \
        | C1 /3({dst, src1}) ib(imm) o32 \
        | REX.W C1 /3({dst, src1}) ib(imm) \
        | C0 /3({dst, src1}) ib(imm)"
)]
#[derive(PartialEq)]
pub struct RcrRi {
    pub src1: ValueId,
    pub flags: ValueId,
    pub imm: i64,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
