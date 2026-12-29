use super::*;

/// `shrd`（内存、寄存器、立即数）
#[mlir::op(
    "x86.shrd_mri",
    asmfmt = "shrd $addr:m16, $src1:r16, $imm:imm8 \
        | shrd $addr:m32, $src1:r32, $imm:imm8 \
        | shrd $addr:m64, $src1:r64, $imm:imm8",
    mcfmt = "66 0F AC /r(src1, addr) ib(imm) o16 \
        | 0F AC /r(src1, addr) ib(imm) o32 \
        | REX.W 0F AC /r(src1, addr) ib(imm)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct ShrdMri {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub imm: i64,
    pub enc: EncVariant,
    #[dtype]
    pub eflags: Eflags,
}
