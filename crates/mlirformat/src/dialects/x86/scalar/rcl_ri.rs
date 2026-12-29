use super::*;

/// `rcl`（寄存器、立即数）
#[mlir::op(
    "x86.rcl_ri",
    asmfmt = "rcl $dst:r16, $imm:imm8 \
        | rcl $dst:r32, $imm:imm8 \
        | rcl $dst:r64, $imm:imm8 \
        | rcl $dst:r8, $imm:imm8",
    mcfmt = "66 C1 /2({dst, src1}) ib(imm) o16 \
        | C1 /2({dst, src1}) ib(imm) o32 \
        | REX.W C1 /2({dst, src1}) ib(imm) \
        | C0 /2({dst, src1}) ib(imm)"
)]
#[derive(PartialEq)]
pub struct RclRi {
    pub src1: ValueId,
    pub flags: ValueId,
    pub imm: i64,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
