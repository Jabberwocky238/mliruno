use super::*;

/// `shrd`（寄存器、寄存器、立即数）
#[mlir::op(
    "x86.shrd_rri",
    asmfmt = "shrd $dst:r16, $src2:r16, $imm:imm8 \
        | shrd $dst:r32, $src2:r32, $imm:imm8 \
        | shrd $dst:r64, $src2:r64, $imm:imm8",
    mcfmt = "66 0F AC /r(src2, {dst, src1}) ib(imm) o16 \
        | 0F AC /r(src2, {dst, src1}) ib(imm) o32 \
        | REX.W 0F AC /r(src2, {dst, src1}) ib(imm)"
)]
#[derive(PartialEq)]
pub struct ShrdRri {
    pub src1: ValueId,
    pub src2: ValueId,
    pub imm: i64,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
