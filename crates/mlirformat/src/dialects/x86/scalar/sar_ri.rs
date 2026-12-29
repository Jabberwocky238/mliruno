use super::*;

/// `sar`（寄存器、立即数）
#[mlir::op(
    "x86.sar_ri",
    asmfmt = "sar $dst:r16, $imm:imm8 \
        | sar $dst:r32, $imm:imm8 \
        | sar $dst:r64, $imm:imm8 \
        | sar $dst:r8, $imm:imm8",
    mcfmt = "66 C1 /7({dst, src1}) ib(imm) o16 \
        | C1 /7({dst, src1}) ib(imm) o32 \
        | REX.W C1 /7({dst, src1}) ib(imm) \
        | C0 /7({dst, src1}) ib(imm)"
)]
#[derive(PartialEq)]
pub struct SarRi {
    pub src1: ValueId,
    pub imm: i64,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
